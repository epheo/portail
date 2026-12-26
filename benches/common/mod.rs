//! What the micro benches measure: wall time by default, or user-space
//! instructions retired under `BENCH_MEASURE=instructions`, the count the
//! regression gate compares. Wall time moves with code placement alone,
//! by 16-24% on byte-identical code; the instruction count does not.

use criterion::measurement::{Measurement, ValueFormatter};
use criterion::Throughput;

mod counter;

/// Whether `BENCH_MEASURE` asks for instructions. Anything but the two
/// known values panics: a typo must not gate on the wrong unit.
pub fn instructions_requested() -> bool {
    match std::env::var("BENCH_MEASURE").as_deref() {
        Ok("instructions") => true,
        Ok("time") | Err(std::env::VarError::NotPresent) => false,
        other => panic!("BENCH_MEASURE must be instructions or time, got {other:?}"),
    }
}

/// Whether the command line names a criterion baseline itself.
pub fn baseline_flag_given() -> bool {
    const FLAGS: [&str; 6] = [
        "-s",
        "-b",
        "--save-baseline",
        "--baseline",
        "--baseline-lenient",
        "--discard-baseline",
    ];
    std::env::args().skip(1).any(|arg| {
        FLAGS
            .iter()
            .any(|f| arg == *f || arg.starts_with(&format!("{f}=")))
    })
}

/// `main` for a gated bench binary: each target runs once, under the
/// measurement `BENCH_MEASURE` picks.
macro_rules! bench_main {
    ($config:expr; $($target:path),+ $(,)?) => {
        fn main() {
            if common::instructions_requested() {
                // No plots: samples that never vary give plotters a NaN
                // range, and it panics.
                let mut c = $config
                    .with_measurement(common::Instructions::open())
                    .without_plots()
                    .configure_from_args();
                // Its own criterion baseline, set after the args, which
                // reset it to "base": compared with the wall-time runs
                // there, every change line would be nonsense.
                if !common::baseline_flag_given() {
                    c = c.save_baseline("instructions".to_owned());
                }
                $($target(&mut c);)+
                c.final_summary();
            } else {
                let mut c = $config.configure_from_args();
                $($target(&mut c);)+
                c.final_summary();
            }
        }
    };
}

/// Instructions this thread retires in user space. Criterion runs every
/// routine on the thread that opened the counter.
pub struct Instructions(counter::Counter);

impl Instructions {
    pub fn open() -> Self {
        Self(counter::Counter::open(0))
    }
}

impl Measurement for Instructions {
    type Intermediate = u64;
    type Value = u64;

    fn start(&self) -> u64 {
        self.0.read()
    }

    fn end(&self, start: u64) -> u64 {
        self.0.read() - start
    }

    fn add(&self, a: &u64, b: &u64) -> u64 {
        a + b
    }

    fn zero(&self) -> u64 {
        0
    }

    fn to_f64(&self, value: &u64) -> f64 {
        *value as f64
    }

    fn formatter(&self) -> &dyn ValueFormatter {
        &InstructionFormatter
    }
}

struct InstructionFormatter;

impl ValueFormatter for InstructionFormatter {
    fn scale_values(&self, _typical: f64, _values: &mut [f64]) -> &'static str {
        "inst"
    }

    fn scale_throughputs(
        &self,
        _typical: f64,
        throughput: &Throughput,
        values: &mut [f64],
    ) -> &'static str {
        let (per, unit) = match *throughput {
            Throughput::Bytes(n) | Throughput::BytesDecimal(n) => (n, "inst/B"),
            Throughput::Elements(n) => (n, "inst/elem"),
            Throughput::Bits(n) => (n, "inst/bit"),
        };
        for v in values.iter_mut() {
            *v /= per as f64;
        }
        unit
    }

    fn scale_for_machines(&self, _values: &mut [f64]) -> &'static str {
        "inst"
    }
}
