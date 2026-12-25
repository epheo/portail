//! Budgets on waits: a step that must progress, a phase that must end.

use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};
use std::time::Duration;

use anyhow::Result;
use tokio::task::coop::has_budget_remaining;

/// Zero means disabled in the config; the streaming loops branch on Option.
#[inline]
pub(crate) fn idle_opt(d: Duration) -> Option<Duration> {
    (!d.is_zero()).then_some(d)
}

/// Await one streaming step under the optional per-step progress budget
/// (None = unbounded). `context` names the stalled party in the error.
/// Shared with the h2 bridge, whose steps are not io::Result-shaped.
#[inline]
pub(crate) async fn progress<T, F>(
    context: &'static str,
    idle: Option<Duration>,
    fut: F,
) -> Result<T>
where
    F: Future<Output = T>,
{
    match idle {
        Some(d) => tokio::time::timeout(d, fut)
            .await
            .map_err(|_| anyhow::anyhow!("{} stalled: no progress within {:?}", context, d)),
        None => Ok(fut.await),
    }
}

/// `fut`, one step of a body, under the optional progress budget, on the
/// connection's timer (see [`within`]). Armed only once `fut` has to wait:
/// most steps find their bytes, or room for them, at once.
pub(super) async fn step_within<T, F>(
    mut timer: Pin<&mut tokio::time::Sleep>,
    idle: Option<Duration>,
    fut: F,
) -> Result<T>
where
    F: Future<Output = std::io::Result<T>>,
{
    let mut fut = std::pin::pin!(fut);
    let mut waits = false;
    let done = std::future::poll_fn(|cx| {
        let had_budget = has_budget_remaining();
        if let Poll::Ready(out) = fut.as_mut().poll(cx) {
            return Poll::Ready(Some(out));
        }
        let Some(idle) = idle else {
            return Poll::Pending;
        };
        if !std::mem::replace(&mut waits, true) {
            // Past the clock's range: no bound, as in `deadline_after`.
            let now = tokio::time::Instant::now();
            let far = Duration::from_secs(86400 * 365 * 30);
            let end = now.checked_add(idle).unwrap_or(now + far);
            timer.as_mut().reset(end);
        }
        expired(timer.as_mut(), had_budget, cx).map(|()| None)
    });
    match done.await {
        Some(out) => Ok(out?),
        None => anyhow::bail!("body stream stalled: no progress within {:?}", idle),
    }
}

/// Whether `timer` has ended, after a poll of what it bounds. As
/// `timeout_at` does: a future that spent the task's budget still has its
/// deadline checked.
fn expired(
    timer: Pin<&mut tokio::time::Sleep>,
    had_budget: bool,
    cx: &mut Context<'_>,
) -> Poll<()> {
    if had_budget && !has_budget_remaining() {
        std::pin::pin!(tokio::task::coop::unconstrained(timer)).poll(cx)
    } else {
        timer.poll(cx)
    }
}

/// Clamp a phase budget by an optional absolute deadline.
/// Returns `min(budget, deadline - now)` if a deadline exists, else the budget.
#[inline]
pub(super) fn clamp_to_deadline(
    budget: Duration,
    deadline: Option<std::time::Instant>,
) -> Duration {
    match deadline {
        Some(d) => budget.min(d.saturating_duration_since(std::time::Instant::now())),
        None => budget,
    }
}

/// `budget` after `start`, or `deadline` when sooner. `None`, no bound, when
/// past the clock's range, as tokio's `timeout` takes such a budget.
pub(super) fn deadline_after(
    start: std::time::Instant,
    budget: Duration,
    deadline: Option<std::time::Instant>,
) -> Option<tokio::time::Instant> {
    let end = match (start.checked_add(budget), deadline) {
        (Some(end), Some(deadline)) => end.min(deadline),
        (end, deadline) => end.or(deadline)?,
    };
    Some(tokio::time::Instant::from_std(end))
}

/// `fut`'s output, or `None` once `deadline` passes first; no deadline, no
/// bound. tokio's `timeout_at` on a timer the connection keeps across its
/// requests: a fresh tokio timer registers in the runtime's one timer wheel
/// under its lock, and takes the lock again to cancel, on every request,
/// while moving a registered timer to a later deadline takes none.
pub(super) async fn within<F: Future>(
    mut timer: Pin<&mut tokio::time::Sleep>,
    deadline: Option<tokio::time::Instant>,
    fut: F,
) -> Option<F::Output> {
    let Some(deadline) = deadline else {
        return Some(fut.await);
    };
    timer.as_mut().reset(deadline);
    let mut fut = std::pin::pin!(fut);
    std::future::poll_fn(|cx| {
        let had_budget = has_budget_remaining();
        if let Poll::Ready(out) = fut.as_mut().poll(cx) {
            return Poll::Ready(Some(out));
        }
        expired(timer.as_mut(), had_budget, cx).map(|()| None)
    })
    .await
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The timer is the connection's, and may have ended long ago.
    #[tokio::test(start_paused = true)]
    async fn a_step_has_its_whole_budget_on_a_timer_that_ended() {
        let mut timer = std::pin::pin!(tokio::time::sleep(Duration::ZERO));
        timer.as_mut().await;
        let second = Duration::from_secs(1);
        for _ in 0..3 {
            let step = async {
                tokio::time::sleep(second * 3 / 4).await;
                Ok(())
            };
            let done = step_within(timer.as_mut(), Some(second), step).await;
            done.expect("cut before its budget");
        }
        let start = tokio::time::Instant::now();
        let stalled = std::future::pending::<std::io::Result<()>>();
        let end = step_within(timer.as_mut(), Some(second), stalled).await;
        assert!(end.is_err());
        let took = start.elapsed();
        assert!(took >= second && took < second * 2, "{took:?}");
    }

    #[tokio::test(start_paused = true)]
    async fn no_budget_and_one_past_the_clock_are_no_bound() {
        let mut timer = std::pin::pin!(tokio::time::sleep(Duration::ZERO));
        timer.as_mut().await;
        for idle in [None, Some(Duration::MAX)] {
            let step = async {
                tokio::time::sleep(Duration::from_secs(9)).await;
                Ok(())
            };
            let done = step_within(timer.as_mut(), idle, step).await;
            assert!(done.is_ok(), "{idle:?}");
        }
    }
}
