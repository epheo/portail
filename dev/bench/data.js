window.BENCHMARK_DATA = {
  "lastUpdate": 1798196700031,
  "repoUrl": "https://github.com/epheo/portail",
  "entries": {
    "Benchmark": [
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "github@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "distinct": true,
          "id": "04cf0e3199f9b30df19f443d4f1b4defacefeaa0",
          "message": "Unscoped mode: class ownership filter, per-Gateway state, serialized apply\n\nOne process watching every Gateway had three faults the scoped path\nnever hits:\n\n- No GatewayClass filtering: portail reconciled Gateways belonging\n  to other controllers - status writes fighting the real owner,\n  ports bound for traffic it was never asked to serve. Unscoped\n  mode now opens a GatewayClass watch and ignores any Gateway whose\n  class does not name this controller (an absent class is not ours\n  to claim; a class watch re-triggers when ownership changes).\n\n- One shared last_applied fingerprint slot: two Gateways'\n  alternating passes never matched it, so the short-circuit never\n  fired and every requeue re-ran the rebuild and all status\n  PATCHes. The fingerprint is now keyed per Gateway and pruned with\n  the config map.\n\n- Concurrent reconciles could interleave merge/build/swap: a pass\n  building from a stale merge could store its table over a newer\n  one, and with listener teardown could close a just-added sibling\n  listener. The apply section now runs under a process-wide async\n  lock; a later pass re-merges from the map already holding the\n  earlier insert. Uncontended in scoped mode.",
          "timestamp": "2026-07-18T01:20:05+02:00",
          "tree_id": "5028eedf6dcf905c45490c66859d5d2a44245096",
          "url": "https://github.com/epheo/portail/commit/04cf0e3199f9b30df19f443d4f1b4defacefeaa0"
        },
        "date": 1784331711523,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 736,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 141,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 230,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 93,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 192,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 382272,
            "range": "± 7586",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 102,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 140,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 133,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 243,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 58,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 171,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 512,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 58,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 170,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 512,
            "range": "± 52",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 62,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 117,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 752,
            "range": "± 139",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 1523,
            "range": "± 235",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 3174,
            "range": "± 276",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 6182,
            "range": "± 377",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 78,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 80,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 78,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 86,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 83,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 81,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 90,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 67,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 81,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 93,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 72,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 79,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 80,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 81,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 37,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 38,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 44,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 25,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection_round_robin",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 189,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 579,
            "range": "± 49",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "github@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "distinct": true,
          "id": "95a07bd6b4d54dff33de4fe7828e370cda9e07f7",
          "message": "Bench gate: enforce locally on owned hardware, CI advisory only\n\nShared-runner variance swamps any honest threshold (a docs-only PR\nmeasured a uniform 1.5-1.6x from hardware alone), so no threshold can be\nboth strict and non-flaky there. The CI workflow keeps tracking history\nand commenting at 150% but never fails a PR. The enforcing gate is\nscripts/bench-gate.sh (make bench-baseline / bench-check): 1.15x against\na baseline recorded on the same machine, with a 2 ns absolute floor\nbecause bencher output is integer ns and the sub-ns benches print 0-1.\nVerified: back-to-back self-check passes (worst drift 1.08x), a halved\nbaseline fails exit 1 naming each bench. Reverts the 200% threshold.",
          "timestamp": "2026-07-18T21:19:43+02:00",
          "tree_id": "955128389aedb30ea8800cf93dbcc145dddd0516",
          "url": "https://github.com/epheo/portail/commit/95a07bd6b4d54dff33de4fe7828e370cda9e07f7"
        },
        "date": 1784403485392,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 892,
            "range": "± 156",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 170,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 274,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 103,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 239,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 500263,
            "range": "± 14742",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 116,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 178,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 157,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 286,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 67,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 193,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 667,
            "range": "± 35",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 67,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 211,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 660,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 89,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 122,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 887,
            "range": "± 31",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 1681,
            "range": "± 82",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 3388,
            "range": "± 88",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 6815,
            "range": "± 206",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 81,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 83,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 81,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 94,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 85,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 83,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 90,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 67,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 83,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 98,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 76,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 86,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 96,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 96,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 60,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 61,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 63,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 35,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection_round_robin",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 171,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 52,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 662,
            "range": "± 125",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "github@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "distinct": true,
          "id": "e58261a438a738917806a2b980d289cb44ffc32a",
          "message": "Opt-in access logs: one JSON line per completed HTTP response\n\n--access-log <PATH> (\"-\" = stdout), off by default; disabled costs the\nhot path one relaxed load per request. Request fields are copied out at\nparse time (the buffer is reused for the response phase), the line goes\nto a dedicated writer through a bounded channel, and a sink slower than\nthe request rate sheds lines into portail_access_log_dropped_total\nrather than slowing the data path. Response status is recorded on\nConnectionState.last_status at each emit site (fail helpers included);\nforward_response_headers now returns the error status it wrote instead\nof an anonymous None. Attacker-controlled fields (method, path, Host)\nare JSON-escaped. Throughput held at 334-356k req/s.",
          "timestamp": "2026-07-19T22:28:25+02:00",
          "tree_id": "0a5d9dfe9e580036c4627f84f4a99fab5380e658",
          "url": "https://github.com/epheo/portail/commit/e58261a438a738917806a2b980d289cb44ffc32a"
        },
        "date": 1784494026373,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 912,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 173,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 268,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 98,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 235,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 485706,
            "range": "± 16474",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 112,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 174,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 163,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 286,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 69,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 195,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 663,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 69,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 195,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 664,
            "range": "± 28",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 92,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 123,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 887,
            "range": "± 27",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 1677,
            "range": "± 73",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 3389,
            "range": "± 229",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 6819,
            "range": "± 672",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 82,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 89,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 82,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 90,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 85,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 83,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 91,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 68,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 81,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 99,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 76,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 83,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 99,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 99,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 60,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 61,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 63,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection_round_robin",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 170,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 53,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 656,
            "range": "± 161",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5890130954be00dd76484409b15cd13365c35acc",
          "message": "Per-client rate limiting via RateLimitPolicy CRD (#12)",
          "timestamp": "2026-07-28T15:08:27+02:00",
          "tree_id": "d0ad40530d0b529445a186d71d0997499b7a05d5",
          "url": "https://github.com/epheo/portail/commit/5890130954be00dd76484409b15cd13365c35acc"
        },
        "date": 1785245382907,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 882,
            "range": "± 68",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 173,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 256,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 98,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 255,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 481708,
            "range": "± 14898",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 110,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 174,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 156,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 241,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 66,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 209,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 687,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 66,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 209,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 687,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 89,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 122,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 765,
            "range": "± 29",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 1412,
            "range": "± 42",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 2960,
            "range": "± 186",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 5684,
            "range": "± 251",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 84,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 86,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 84,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 93,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 89,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 86,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 95,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 70,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 82,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 92,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 78,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 84,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 96,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 96,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 63,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 66,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 67,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection_round_robin",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 184,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 53,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 711,
            "range": "± 139",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "distinct": true,
          "id": "99a1630ac5021f4a03e088c13aec2ed41d8f5a10",
          "message": "Request sniff: accept every HTTP method, not just the seven common ones",
          "timestamp": "2026-09-15T21:47:57+02:00",
          "tree_id": "63b3f88d134f57918607d588339343b0603ecbcc",
          "url": "https://github.com/epheo/portail/commit/99a1630ac5021f4a03e088c13aec2ed41d8f5a10"
        },
        "date": 1789502939646,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 671,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 140,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 197,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 81,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 188,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 373995,
            "range": "± 8684",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 90,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 139,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 127,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 222,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 56,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 185,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 496,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 56,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 184,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 499,
            "range": "± 27",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 71,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 107,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 667,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 1345,
            "range": "± 34",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 2710,
            "range": "± 55",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 5445,
            "range": "± 266",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 68,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 70,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 69,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 76,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 72,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 70,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 78,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 58,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 69,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 90,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 65,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 70,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 78,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 78,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 47,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 48,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 49,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 29,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 24,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection_round_robin",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 156,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 43,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 449,
            "range": "± 74",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 14,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "distinct": true,
          "id": "2b236fa2cb055dc956d938e3c47cc9dfbf7b3a8f",
          "message": "Health: never abandon a parked backend; probe with capped backoff\n\nA backend marked unhealthy receives no traffic, so the \"future passive\nfailure\" that was supposed to restart probing after 30 attempts can never\nhappen. A Service that was down longer than five minutes stayed at 503 until\nthe process restarted, even after it came back. def.ms hit this after five\ndays without endpoints.\n\nThe probe now backs off from 10s to 5min and keeps going until the backend\nanswers or clear() drops the entry.\n\nCo-Authored-By: Claude Fable 5.1 <noreply@anthropic.com>",
          "timestamp": "2026-10-04T23:05:31+02:00",
          "tree_id": "97b66510f848ef47546b985c3dcc7afabb7cf371",
          "url": "https://github.com/epheo/portail/commit/2b236fa2cb055dc956d938e3c47cc9dfbf7b3a8f"
        },
        "date": 1791149850973,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 879,
            "range": "± 46",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 169,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 235,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 98,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 236,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 493847,
            "range": "± 16768",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 99,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 167,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 144,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 274,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 64,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 248,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 694,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 64,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 247,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 694,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 97,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 128,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 759,
            "range": "± 32",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 1533,
            "range": "± 80",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 2802,
            "range": "± 101",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 5625,
            "range": "± 341",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 88,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 90,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 87,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 96,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 92,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 90,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 99,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 67,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 80,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 99,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 76,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 82,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 94,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 94,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 59,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 61,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 63,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection_round_robin",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 170,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 49,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 554,
            "range": "± 87",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "github@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "distinct": true,
          "id": "f8e5ba9f898e51fde27c33069b40edac8ec162c4",
          "message": "Empty lines: before the first request too, and across reads\n\nEmpty lines were only skipped on keepalive iterations, and a read ending\ninside one (a lone CR) closed the connection.\n\n- CRLF pairs opening a connection are dropped when an HTTP request-line\n  follows. Otherwise the bytes stay as sent, for TCP routing.\n- A read that ends inside the empty lines is extended before deciding,\n  within client_header_timeout like a request head. Between keepalive\n  requests, complete empty lines still wait as long as the idle wait.",
          "timestamp": "2026-10-21T03:10:56+02:00",
          "tree_id": "8db63772a32f0f00ecda76852f1654b555e16c22",
          "url": "https://github.com/epheo/portail/commit/f8e5ba9f898e51fde27c33069b40edac8ec162c4"
        },
        "date": 1792546253470,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 323,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 76,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 67,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 31,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 97,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 189603,
            "range": "± 20343",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 49,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 62,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 59,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 67,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 25,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 55,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 146,
            "range": "± 28",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 26,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 55,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 146,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 31,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 36,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 89,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 159,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 307,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 617,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 30,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 30,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 30,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 30,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 31,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 28,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 31,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 35,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 32,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 34,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 33,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 34,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 31,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 19,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection_round_robin",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 156,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 28,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 595,
            "range": "± 161",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 8,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 0,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "github@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "86a9ca51fa64a5fe6293130d93779cfaeb830612",
          "message": "Control-plane correctness: one attachment truth, one validation funnel, exact status, shared TLS ports (#17)\n\nControl-plane correctness, wave 2 of the v0.1.22 audit. Builds on\nv0.1.26.\nThe data plane now serves exactly what status says, every route is\nchecked once by one funnel, and status is exact and cheap.\n\n## Attachment has one source of truth\n- The reconciler emits the listeners each parentRef was accepted by; the\ntable no longer re-derives attachment from raw parentRefs. allowedRoutes\nnamespaces and kinds were bypassed before, and a ref to another\nnamespace's Gateway of the same name attached.\n- A parentRef without `namespace` means the route's own namespace.\n- TCP/UDP routes attach like HTTP routes: bare and port-only refs and\nevery parentRef work; the oldest route owns an L4 listener, later ones\nreport Conflicted.\n- An invalid backendRef keeps its weight and fails its share (HTTP 500,\nL4 close), per HTTPBackendRef.\n- Equally specific routes tie-break by creationTimestamp, then\n\"{namespace}/{name}\".\n- Conflicted listeners are not served; HTTPS and TLS passthrough share a\nport when their hostnames differ.\n\n## One validation funnel\n- One step checks and compiles each HTTP route (config/compile.rs) for\nfiles and Kubernetes alike; the table build consumes it, so each regex\ncompiles once.\n- One bad route is rejected alone (Accepted=False, UnsupportedValue or\nIncompatibleFilters); the rest of the table goes live. Before, it failed\nthe whole Gateway's build.\n- Regexes match the whole path, header or query value.\n- Mirror fractions are exact; a rule without matches matches every path;\nPathPrefix ignores a trailing slash.\n- Route checks are cached per route generation; a table build sorts once\n(4000 rules: 28 ms to 1 ms).\n\n## Request time\n- Dot-segments are removed before matching (RFC 3986 5.2.4, %2e counts\nas a dot), and the backend gets that path: /x/../admin no longer slips\npast the rule guarding /admin. A dot-segment with path parameters\n(/..;/) gets a 400.\n- URLRewrite and redirects keep the query string; a value's own query\njoins the request's with '&'.\n- 429s count only as rate-limited, not as dispatched; an h2 refused\nstream and a malformed chunked body count as rejected.\n- Route misses allocate nothing; L4 route misses log once per window.\n- Every route kind and mirrors reach headless Services on their\ntargetPort and ExternalName Services at all.\n\n## Controller status\n- Status is built without timestamps and written only where it differs\nfrom the store; spec bumps, wipes and recreations are healed.\n- A route or policy that moves away loses our status entry on the old\nGateway.\n- Listener Programmed follows the real bind; attachedRoutes counts\nattached routes that are not accepted.\n- portail.epheo.eu/Network addresses bind their resolved IP (they never\nbound before, so the wildcard served every network). A failed NAD read\nkeeps the last IP; listeners move between the wildcard and a specific\naddress in one pass.\n- API load is scoped to the backends this Gateway routes to; named\ntargetPorts resolve by Service port name and are cached; optional CRDs\ninstalled later get their watch without a restart.\n- Config and route table publish as one pair; reflector caches drop\nmanagedFields.\n- RBAC examples: status verbs are patch only, gatewayclasses/status\ndropped, NAD get added.\n\n## Shared TLS ports\n- Each TLS port serves by a plan published per pass and read per\nconnection: mode and cert changes need no rebind, and a deleted\nlistener's cert stops being served.\n- SNI selects a listener by precedence across HTTPS and TLS (exact,\nwildcard, catch-all); no SNI goes to the catch-all.\n- TLS routes match only within their listener. A bad cert rotation keeps\nthe last good certs; a listener whose own certs failed refuses its SNI.\n- A TLS listener in Terminate mode is rejected (UnsupportedProtocol):\nTLSRoute is served as passthrough only.\n\n## Behavior changes\n- Routes may stop being served where their status already said they were\nnot attached (allowedRoutes, other-namespace refs, conflicted\nlisteners).\n- An invalid backendRef's share fails instead of moving to the valid\nbackends.\n- Regexes are full matches; paths with dot-segments route and forward\nnormalized; /..;/ is a 400.\n- File configs: conflicting protocols on one port, a mirror with both\npercent and fraction, and repeated filters fail to load; a redirect\nbeside backendRefs loads with a warning.\n- portail_http_requests_total no longer counts 429s.\n- Network addresses now bind; an unresolved one binds nothing (never the\nwildcard).\n- Status writes are fewer and exact; reconcile_runs_total means rebuilt\nor wrote status.\n\n## Evidence\n- Tests: lib 607 (472 on v0.1.26); integration: parser 69, proxy 45, h2\n24, tls 3, udp 5, hot-path allocations 7. Every commit builds.\n- Replay of the 15 smuggling scenarios: unchanged, all closed.\n- cargo deny: ok.\n- Throughput A/B vs v0.1.26, 3 interleaved rounds: neutral (no-filter 1\nbackend 469.6k vs 468.7k req/s, 4 backends 456.1k vs 455.2k, filter\n465.3k vs 463.5k); p50 and p99 unchanged. Churn neutral.\n- Instructions per request: +1.8% (path normalization and the added\nchecks); cycles within 0.5%.\n- Criterion: routing benches were rewritten with opaque inputs (old\nbodies let the compiler hoist lookups), so their numbers moved with the\nbodies; parse benches flagged by the gate are a layout artifact of the\nbench binary (rebuilt without the added bench group they match v0.1.26).\n- Peer review: /code-review xhigh on the integrated wave, then high and\nthree medium rounds on the fix packages; every finding triaged.\n\n## Deferred\n- A cert made unusable by a revoked ReferenceGrant keeps serving when\nevery cert on its port fails (as today); fixed by the controller split,\nwhich sends certs explicitly.\n- TCP and UDP listeners on one (address, port) cannot both bind yet.\n- Legacy unscoped mode still merges Gateways by port.",
          "timestamp": "2026-10-21T16:10:33+02:00",
          "tree_id": "e5178564695808cc92c07d3559cb32cea74355a4",
          "url": "https://github.com/epheo/portail/commit/86a9ca51fa64a5fe6293130d93779cfaeb830612"
        },
        "date": 1792593315853,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 346,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 65,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 65,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 29,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 46,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 196914,
            "range": "± 11223",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 50,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 64,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 60,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 63,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 78,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 87,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 93,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 134,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 182,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 28,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 217,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 28,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 56,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 143,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 27,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 55,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 143,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 32,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 35,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 87,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 165,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 309,
            "range": "± 25",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 602,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 28,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 33,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 29,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 29,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 28,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 30,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 26,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 39,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 30,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 31,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 6,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 46,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 38,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 38,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 28,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 30,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 28,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 41,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 18,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 62,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 69,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 137,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 29,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 379,
            "range": "± 89",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 20,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 915850,
            "range": "± 46170",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 7,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 0,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "github@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "distinct": true,
          "id": "2cd5061b8e70d0fc06a13f6bbafd8c8a52094a06",
          "message": "Release: a vX.Y.Z tag publishes a release; main publishes only its image\n\nEvery push to main used to bump the patch version, commit it to main, tag and release.\nThat commit landed after each merge, so a branch rebased before it could no longer be rebase-merged.\nNow CI never commits to main:\n- a push to main runs CI and conformance, then pushes the :main and :sha-<commit> images;\n- a vX.Y.Z tag runs the same gates, checks Cargo.toml and the conformance harness already say X.Y.Z, then pushes :X.Y.Z, :X.Y and :latest and creates the GitHub release.\nscripts/release.sh X.Y.Z sets those versions for the release commit.\n:latest now means the last release, not the last commit on main.",
          "timestamp": "2026-10-21T16:36:11+02:00",
          "tree_id": "8a32672057ec8d6ec51c5474223bc81ae4afe386",
          "url": "https://github.com/epheo/portail/commit/2cd5061b8e70d0fc06a13f6bbafd8c8a52094a06"
        },
        "date": 1792595086288,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 511,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 116,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 106,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 54,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 89,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 279783,
            "range": "± 7050",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 83,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 105,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 97,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 104,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 129,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 130,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 136,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 219,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 256,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 14,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 290,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 45,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 96,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 229,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 45,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 95,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 230,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 66,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 127,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 202,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 376,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 675,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 54,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 56,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 54,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 53,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 54,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 56,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 54,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 47,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 54,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 64,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 57,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 56,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 84,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 5,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 67,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 67,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 37,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 48,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 51,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 34,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 29,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 44,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 77,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 105,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 176,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 38,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 512,
            "range": "± 31",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 51,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 50,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 54,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1144742,
            "range": "± 19639",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 0,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 11,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "github@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "distinct": true,
          "id": "167cb7a1c1d2cb6b3fd0cd4bb36941e640f794ca",
          "message": "Proxy: a connection's read buffer starts at 4 KiB, unzeroed, grown on need\n\nEvery accepted connection zeroed a 64 KiB buffer up front: memset was\n14% of user cycles under churn.\nReads now land in the buffer's spare capacity, never zeroed.\nIt starts at 4 KiB and doubles as a head needs, up to the same 64 KiB:\na head that does not end within it still gets the 431.\nA read that fills the buffer takes what else has already arrived, as\none 64 KiB read did: a body sent whole with its head is still held for\na replay.\nBody reads and the lingering close still take up to 64 KiB at a time,\nso a connection grows to 64 KiB once a body streams through it.\n\nMeasured on the pre-wave-2 base (churn_conn, 3 interleaved rounds,\nmedians, previous commit -> this):\n  user CPU per connection 7.02 -> 5.90 us (-16%)\n  sys CPU per connection 27.77 -> 25.07 us (-9.7%)\n  64 KiB up front, unzeroed: user 5.56, sys 25.63 us (within noise of\n  4 KiB: the zeroing was the cost)\nnf1 guard: req/s and latency unchanged.",
          "timestamp": "2026-10-21T21:02:24+02:00",
          "tree_id": "c5d790feec81526eeef051eb9be6eb53b690fec4",
          "url": "https://github.com/epheo/portail/commit/167cb7a1c1d2cb6b3fd0cd4bb36941e640f794ca"
        },
        "date": 1792611052693,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 608,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 130,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 137,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 58,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 96,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 370663,
            "range": "± 10234",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 104,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 124,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 116,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 125,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 158,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 168,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 186,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 306,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 347,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 33,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 399,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 51,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 102,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 280,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 51,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 102,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 280,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 39,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 70,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 150,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 217,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 364,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 633,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 58,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 58,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 58,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 57,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 59,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 58,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 58,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 52,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 60,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 70,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 62,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 64,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 5,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 91,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 70,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 70,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 58,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 61,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 62,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 61,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 73,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 44,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 38,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 64,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 97,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 123,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 143,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 54,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 453,
            "range": "± 52",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 87,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 67,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 70,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1218096,
            "range": "± 33538",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "github@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "distinct": true,
          "id": "285ed0154c8a82e1afcb6f079e420750df68eb34",
          "message": "Release v0.1.28",
          "timestamp": "2026-10-21T21:27:30+02:00",
          "tree_id": "bcf8d7bae50df971ea30425eaadcfeb6636f96fe",
          "url": "https://github.com/epheo/portail/commit/285ed0154c8a82e1afcb6f079e420750df68eb34"
        },
        "date": 1792612610959,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 611,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 123,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 121,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 52,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 90,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 339895,
            "range": "± 21850",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 98,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 120,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 114,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 121,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 170,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 175,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 187,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 321,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 370,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 17,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 420,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 51,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 111,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 292,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 51,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 111,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 293,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 39,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 81,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 157,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 227,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 376,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 644,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 58,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 58,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 58,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 62,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 59,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 58,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 69,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 53,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 61,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 73,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 62,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 64,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 5,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 98,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 71,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 71,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 54,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 61,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 58,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 54,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 68,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 38,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 67,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 99,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 124,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 163,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 54,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 602,
            "range": "± 145",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 88,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 64,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 40,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 69,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1278168,
            "range": "± 39167",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "github@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "distinct": true,
          "id": "9fd0513d38b199831b371fdb4ebf57c4e0b9969e",
          "message": "Cargo: tokio 1.54.1 replaces the yanked 1.54.0\n\nRUSTSEC-2026-0384: a race between Interval::poll_tick and the time\ndriver can drop a timer entry the driver is firing (use-after-free).\nv0.1.25 to v0.1.28 ship 1.54.0; the rate-limit sweep and DNS refresh\nuse Interval on the multi-threaded runtime.",
          "timestamp": "2026-10-25T13:40:57+01:00",
          "tree_id": "9915a483618dd81a2d40d5e0f117c35679a03b9a",
          "url": "https://github.com/epheo/portail/commit/9fd0513d38b199831b371fdb4ebf57c4e0b9969e"
        },
        "date": 1792933840627,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 612,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 125,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 128,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 52,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 90,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 355839,
            "range": "± 10405",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 86,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 109,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 104,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 110,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 156,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 176,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 185,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 306,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 380,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 408,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 51,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 104,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 281,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 51,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 104,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 282,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 50,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 75,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 164,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 224,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 378,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 632,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 58,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 58,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 58,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 57,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 59,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 58,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 60,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 53,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 61,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 71,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 62,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 64,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 5,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 99,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 71,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 71,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 57,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 60,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 62,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 61,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 73,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 44,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 40,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 66,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 97,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 123,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 161,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 54,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 420,
            "range": "± 63",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 89,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 68,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 40,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 73,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1159706,
            "range": "± 53085",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "github@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "distinct": true,
          "id": "96bede55bbd393010f74947248cd694333c727cc",
          "message": "Release v0.1.29",
          "timestamp": "2026-10-25T14:42:26+01:00",
          "tree_id": "77a3ecb00171fcdab6367cc12360e30e6dec7d04",
          "url": "https://github.com/epheo/portail/commit/96bede55bbd393010f74947248cd694333c727cc"
        },
        "date": 1792937151823,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 350,
            "range": "± 47",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 66,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 65,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 30,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 48,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 198033,
            "range": "± 16081",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 51,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 65,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 61,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 63,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 79,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 83,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 88,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 130,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 178,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 26,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 208,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 26,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 51,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 144,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 25,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 51,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 142,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 32,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 36,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 89,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 156,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 307,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 597,
            "range": "± 29",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 28,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 29,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 28,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 30,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 29,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 29,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 30,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 30,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 37,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 30,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 31,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 46,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 38,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 38,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 29,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 30,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 30,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 42,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 22,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 18,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 34,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 60,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 27,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 85,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 140,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 30,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 376,
            "range": "± 54",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 44,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 20,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 36,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 932525,
            "range": "± 147553",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 8,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 0,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "github@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "bdcd8f4ff3ceaf9dc25ce589937af00335f04b72",
          "message": "Wave 4: controller and per-Gateway data planes (#23)\n\nSplits portail into a leader-elected controller and one data plane per Gateway. See the PR for the design, validation and upgrade notes.",
          "timestamp": "2026-10-25T20:20:53+01:00",
          "tree_id": "a527e3eb9188ed3f411280267632d8ff0ffaf956",
          "url": "https://github.com/epheo/portail/commit/bdcd8f4ff3ceaf9dc25ce589937af00335f04b72"
        },
        "date": 1792957901205,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 594,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 132,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 123,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 56,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 91,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 371204,
            "range": "± 7497",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 89,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 110,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 105,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 114,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 141,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 180,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 177,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 301,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 349,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 33,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 408,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 50,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 120,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 316,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 50,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 126,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 315,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 39,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 76,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 150,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 221,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 360,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 630,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 58,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 58,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 58,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 58,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 59,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 58,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 60,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 52,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 60,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 71,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 63,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 64,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 5,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 92,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 73,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 73,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 55,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 57,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 58,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 54,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 70,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 44,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 66,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 100,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 124,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 157,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 53,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 420,
            "range": "± 62",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 86,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 67,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1062677,
            "range": "± 12779",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "github@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "distinct": true,
          "id": "ee7d8fe19d89c39e078eaed5569f06914d01a1d3",
          "message": "Tests: the controller process test's apiserver answers the group list",
          "timestamp": "2026-10-25T22:25:22+01:00",
          "tree_id": "3039e19430312a01e8ea78ad84a91ba250042141",
          "url": "https://github.com/epheo/portail/commit/ee7d8fe19d89c39e078eaed5569f06914d01a1d3"
        },
        "date": 1792965320788,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 591,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 132,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 123,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 57,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 91,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 373840,
            "range": "± 10956",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 89,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 111,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 104,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 114,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 144,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 180,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 176,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 304,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 353,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 35,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 410,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 50,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 120,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 316,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 50,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 120,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 316,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 39,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 76,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 153,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 219,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 358,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 632,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 59,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 58,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 58,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 58,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 59,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 58,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 60,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 52,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 60,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 71,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 63,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 65,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 5,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 91,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 73,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 73,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 55,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 57,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 58,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 54,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 69,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 66,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 97,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 123,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 7,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 158,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 54,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 454,
            "range": "± 75",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 88,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 62,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 40,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 69,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1139203,
            "range": "± 31912",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "github@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "distinct": true,
          "id": "58db6e2c478e1a29b7089ddee70239a3b4f0c3ac",
          "message": "Release v0.2.0",
          "timestamp": "2026-10-25T22:59:59+01:00",
          "tree_id": "4fd85c02876fbe9f58fb869487fba16b2a77fd27",
          "url": "https://github.com/epheo/portail/commit/58db6e2c478e1a29b7089ddee70239a3b4f0c3ac"
        },
        "date": 1792967080995,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 339,
            "range": "± 51",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 68,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 67,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 33,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 48,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 204615,
            "range": "± 6114",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 51,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 63,
            "range": "± 37",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 59,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 65,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 81,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 79,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 82,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 137,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 180,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 210,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 27,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 53,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 154,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 28,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 56,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 161,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 33,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 38,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 80,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 134,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 251,
            "range": "± 35",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 478,
            "range": "± 76",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 30,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 31,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 31,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 31,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 31,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 32,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 28,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 39,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 31,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 6,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 46,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 35,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 35,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 28,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 29,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 30,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 40,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 22,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 18,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 60,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 70,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 148,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 515,
            "range": "± 139",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 47,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 21,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 37,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 925433,
            "range": "± 115949",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 8,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 0,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "github@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "distinct": true,
          "id": "dd40bb33f8e256b4bfe9f7ec84de6fbd1c9c0212",
          "message": "Docs: the sync endpoint takes TLS 1.2 too, the answers that confirm, and 503s over the review share",
          "timestamp": "2026-10-25T23:56:03+01:00",
          "tree_id": "f734a4b940e3c0bec2124972d5dfbbe02c6a6889",
          "url": "https://github.com/epheo/portail/commit/dd40bb33f8e256b4bfe9f7ec84de6fbd1c9c0212"
        },
        "date": 1792970989389,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 584,
            "range": "± 29",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 131,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 125,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 59,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 107,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 341477,
            "range": "± 14376",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 92,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 110,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 104,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 112,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 144,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 141,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 148,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 253,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 294,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 40,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 336,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 51,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 122,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 275,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 50,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 119,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 279,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 35,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 80,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 153,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 250,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 470,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 865,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 65,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 66,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 65,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 64,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 66,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 65,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 66,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 60,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 66,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 77,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 66,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 67,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 4,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 98,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 5,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 73,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 74,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 39,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 40,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 46,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 60,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 40,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 33,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 52,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 93,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 32,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 126,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 19,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 214,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 45,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 722,
            "range": "± 109",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 60,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 55,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 34,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 62,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1687226,
            "range": "± 26952",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "github@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "distinct": true,
          "id": "668c64ab175ca0a77c579851109cca739575cbcc",
          "message": "Release v0.2.1",
          "timestamp": "2026-10-26T01:14:59+01:00",
          "tree_id": "5202663888e983fa06e196e37f0e7b0abfdc5432",
          "url": "https://github.com/epheo/portail/commit/668c64ab175ca0a77c579851109cca739575cbcc"
        },
        "date": 1792975482845,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 499,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 108,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 106,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 53,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 91,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 290375,
            "range": "± 10749",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 79,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 93,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 89,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 99,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 127,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 125,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 128,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 214,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 257,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 14,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 303,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 42,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 99,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 251,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 41,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 100,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 258,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 30,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 68,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 136,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 223,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 408,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 741,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 54,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 56,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 55,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 53,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 57,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 57,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 54,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 45,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 52,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 64,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 56,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 54,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 4,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 87,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 5,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 65,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 66,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 42,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 51,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 32,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 26,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 45,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 82,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 110,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 184,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 39,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 557,
            "range": "± 45",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 54,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 49,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 26,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 48,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1139933,
            "range": "± 16283",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 0,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 12,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "github@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "distinct": true,
          "id": "319140b88d4ad5ebc87ef22e1ae0b51605c095ff",
          "message": "Conformance: the suite runs in UBI 10 minimal",
          "timestamp": "2026-10-31T13:16:19+01:00",
          "tree_id": "45548c42f3a4792a91a8850db8a1b22bb7db4f01",
          "url": "https://github.com/epheo/portail/commit/319140b88d4ad5ebc87ef22e1ae0b51605c095ff"
        },
        "date": 1793450806020,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 620,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 129,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 122,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 57,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 95,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 393690,
            "range": "± 19061",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 90,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 112,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 107,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 123,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 165,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 179,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 176,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 315,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 341,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 413,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 50,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 119,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 313,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 50,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 119,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 313,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 39,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 79,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 165,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 242,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 400,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 712,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 60,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 58,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 60,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 66,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 58,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 58,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 69,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 51,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 65,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 81,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 67,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 69,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 5,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 91,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 71,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 71,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 54,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 56,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 57,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 58,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 71,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 66,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 97,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 126,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 158,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 53,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 472,
            "range": "± 56",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 85,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 61,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 40,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 69,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1160271,
            "range": "± 27940",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "github@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "distinct": true,
          "id": "c1d9da853b2563b07ae6bbb193619376178b468c",
          "message": "Controller: routes to ExternalName Services are refused unless GatewayParameters allow them",
          "timestamp": "2026-11-10T22:41:47+01:00",
          "tree_id": "6c6c2c738cd8451cf4683b0a0cbcdff8447ce985",
          "url": "https://github.com/epheo/portail/commit/c1d9da853b2563b07ae6bbb193619376178b468c"
        },
        "date": 1794349138577,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 600,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 129,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 123,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 63,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 108,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 346323,
            "range": "± 11838",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 92,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 111,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 104,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 117,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 150,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 149,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 154,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 256,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 304,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 41,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 352,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 49,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 115,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 297,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 49,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 117,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 298,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 36,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 80,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 156,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 252,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 475,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 863,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 64,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 66,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 63,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 63,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 64,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 64,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 64,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 52,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 63,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 76,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 65,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 64,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 5,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 13,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 98,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 76,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 75,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 39,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 39,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 41,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 51,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 60,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 36,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 31,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 53,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 94,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 43,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 132,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 19,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 213,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 47,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 762,
            "range": "± 284",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 63,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 57,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 31,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 56,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1707259,
            "range": "± 41394",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 14,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "github@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "distinct": true,
          "id": "d1301f6e4cf74c803d8976e1d424527aa16d4935",
          "message": "Controller: the GatewayClass condition waits for review budgets per Gateway; held polls still share the 1024",
          "timestamp": "2026-11-10T23:17:21+01:00",
          "tree_id": "8c63b556051e432e7273c03699232f9b83fdc94f",
          "url": "https://github.com/epheo/portail/commit/d1301f6e4cf74c803d8976e1d424527aa16d4935"
        },
        "date": 1794351068240,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 621,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 127,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 121,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 56,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 95,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 371867,
            "range": "± 27710",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 88,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 110,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 104,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 124,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 165,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 179,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 178,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 312,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 343,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 33,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 417,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 50,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 119,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 313,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 50,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 120,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 315,
            "range": "± 26",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 39,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 79,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 162,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 240,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 399,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 708,
            "range": "± 41",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 61,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 58,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 61,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 66,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 58,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 59,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 69,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 51,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 65,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 82,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 67,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 69,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 5,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 91,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 71,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 71,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 54,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 56,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 57,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 58,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 72,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 66,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 98,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 128,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 160,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 54,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 551,
            "range": "± 138",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 86,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 62,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 40,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 68,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1161618,
            "range": "± 20026",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "github@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "distinct": true,
          "id": "5d34fa240422dce68841af6708f03632ada3089a",
          "message": "Controller: sync tokens are verified against the issuer keys before any review, reviewed per ServiceAccount",
          "timestamp": "2026-11-11T00:14:07+01:00",
          "tree_id": "dd30c7fc55f00d1f5c5304495e4c5e536856ca41",
          "url": "https://github.com/epheo/portail/commit/5d34fa240422dce68841af6708f03632ada3089a"
        },
        "date": 1794354108832,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 439,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 97,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 92,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 40,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 68,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 280070,
            "range": "± 4290",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 68,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 87,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 81,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 89,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 117,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 114,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 111,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 202,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 243,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 35,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 288,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 40,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 88,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 235,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 40,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 88,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 238,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 36,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 62,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 120,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 192,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 351,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 645,
            "range": "± 32",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 46,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 47,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 46,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 47,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 47,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 47,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 48,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 41,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 48,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 58,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 52,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 53,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 4,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 9,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 73,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 5,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 60,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 60,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 41,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 44,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 41,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 52,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 35,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 50,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 77,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 94,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 5,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 143,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 48,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 385,
            "range": "± 67",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 69,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 48,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 29,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 50,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 978874,
            "range": "± 39311",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 14,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "github@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "distinct": true,
          "id": "f47ed6d9c832253fa5293dd543ac88cf60b89b55",
          "message": "Controller: a condition of portail's own domain it no longer writes is dropped on its next pass",
          "timestamp": "2026-11-11T09:04:41+01:00",
          "tree_id": "4cad72c52abd259f4e9995a3ed87b05c11d5a110",
          "url": "https://github.com/epheo/portail/commit/f47ed6d9c832253fa5293dd543ac88cf60b89b55"
        },
        "date": 1794386092351,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 625,
            "range": "± 27",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 126,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 123,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 59,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 95,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 368386,
            "range": "± 16836",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 89,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 110,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 104,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 118,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 165,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 176,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 179,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 316,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 343,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 35,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 427,
            "range": "± 31",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 53,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 121,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 315,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 53,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 121,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 315,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 51,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 79,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 164,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 241,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 401,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 713,
            "range": "± 39",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 64,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 64,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 64,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 67,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 65,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 64,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 71,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 55,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 67,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 84,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 70,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 71,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 5,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 91,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 71,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 71,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 54,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 56,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 57,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 58,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 71,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 66,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 97,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 126,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 153,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 53,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 456,
            "range": "± 60",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 86,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 61,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 40,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 68,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1123360,
            "range": "± 42247",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "github@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "distinct": true,
          "id": "cbb0c4c4b39f48dd77e5bc55668e938e1d334c1f",
          "message": "Data plane, controller: a dial-out network takes its whole interface off listeners, and fails closed unread",
          "timestamp": "2026-11-11T14:13:57+01:00",
          "tree_id": "75ba8f4e687361a7014a5cb77fd5dab7c93ff5df",
          "url": "https://github.com/epheo/portail/commit/cbb0c4c4b39f48dd77e5bc55668e938e1d334c1f"
        },
        "date": 1794404478307,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 439,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 98,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 93,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 41,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 66,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 272652,
            "range": "± 8987",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 68,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 86,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 81,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 88,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 112,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 115,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 114,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 200,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 246,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 35,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 283,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 40,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 88,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 235,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 40,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 87,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 236,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 36,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 62,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 119,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 192,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 351,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 645,
            "range": "± 29",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 46,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 47,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 46,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 48,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 47,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 47,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 48,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 41,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 48,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 57,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 51,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 53,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 4,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 9,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 73,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 5,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 60,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 60,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 43,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 52,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 50,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 76,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 92,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 5,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 129,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 48,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 419,
            "range": "± 90",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 68,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 48,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 30,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 50,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 992036,
            "range": "± 37534",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 14,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "github@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "distinct": true,
          "id": "391434baf55f1973e49664c06a6afb1748a2e877",
          "message": "Docs: a dial-out network is never the pod's primary network",
          "timestamp": "2026-11-11T15:18:58+01:00",
          "tree_id": "6b98217f62b3c60a846c8f61403077e8da70bff9",
          "url": "https://github.com/epheo/portail/commit/391434baf55f1973e49664c06a6afb1748a2e877"
        },
        "date": 1794408572620,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 586,
            "range": "± 31",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 130,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 125,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 59,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 92,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 379207,
            "range": "± 19199",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 91,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 112,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 107,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 116,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 150,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 167,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 163,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 284,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 322,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 34,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 389,
            "range": "± 36",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 50,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 118,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 318,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 50,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 118,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 314,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 39,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 79,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 160,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 240,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 400,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 710,
            "range": "± 27",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 61,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 58,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 60,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 66,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 58,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 59,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 69,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 51,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 64,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 81,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 67,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 68,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 5,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 91,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 72,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 72,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 55,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 57,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 58,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 54,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 67,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 37,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 65,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 94,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 123,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 162,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 53,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 518,
            "range": "± 78",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 86,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 62,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 40,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 69,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1159463,
            "range": "± 42489",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "github@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "distinct": true,
          "id": "09682bdd08ffeee8a6601f9f01f3de8a3bdd4eb2",
          "message": "Controller, data plane: names dialed directly are all but the marked ClusterIPs; every Service address meets the checks, and the controller never sends a literal name",
          "timestamp": "2026-11-11T16:30:32+01:00",
          "tree_id": "1bb9c8290a89a5d5bd2b5df928384468dede7667",
          "url": "https://github.com/epheo/portail/commit/09682bdd08ffeee8a6601f9f01f3de8a3bdd4eb2"
        },
        "date": 1794412457895,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 316,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 64,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 65,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 30,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 45,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 183934,
            "range": "± 6986",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 47,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 58,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 55,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 60,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 76,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 74,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 75,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 124,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 175,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 24,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 9,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 203,
            "range": "± 43",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 25,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 54,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 150,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 25,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 53,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 147,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 35,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 70,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 120,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 252,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 446,
            "range": "± 37",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 29,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 28,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 28,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 28,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 29,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 28,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 30,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 27,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 29,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 36,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 29,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 30,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 6,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 45,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 34,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 34,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 29,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 40,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 20,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 54,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 26,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 66,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 139,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 29,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 457,
            "range": "± 140",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 54,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 19,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 34,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 945423,
            "range": "± 46918",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 7,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 0,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "16c46f482b6f497f2e89df8fca6ed77722ccf861",
          "message": "Data plane: PROXY v2 to a Service port that asks for it (#42)\n\nData plane: a Service port with appProtocol portail.epheo.eu/proxy-v2 gets a PROXY v2 header",
          "timestamp": "2026-11-12T16:53:15+01:00",
          "tree_id": "4300f409d4803feea076ee44e6da8b64d18a018d",
          "url": "https://github.com/epheo/portail/commit/16c46f482b6f497f2e89df8fca6ed77722ccf861"
        },
        "date": 1794500456203,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 438,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 98,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 93,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 41,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 66,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 273652,
            "range": "± 15848",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 68,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 86,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 81,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 88,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 112,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 116,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 114,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 201,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 235,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 34,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 276,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 40,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 88,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 235,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 40,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 88,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 236,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 36,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 62,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 119,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 192,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 351,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 645,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 46,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 47,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 46,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 47,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 47,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 47,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 48,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 41,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 48,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 58,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 51,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 53,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 4,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 9,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 72,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 5,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 60,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 60,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 42,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 43,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 41,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 53,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 35,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 53,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 76,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 94,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 5,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 116,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 48,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 452,
            "range": "± 112",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 67,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 48,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 51,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1011424,
            "range": "± 61754",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 14,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4ca08f0dfb02869c03b5059fb5fab5776f25523d",
          "message": "CRDs without empty categories; a refused owned watch logs its 403 (#29)\n\n* CRDs: no empty categories list\n\nThe apiserver drops `categories: []` from a stored CRD, so Argo CD saw both CRDs OutOfSync forever.\nA test refuses any empty list in a generated CRD.\n\n* Controller: a refused owned-object watch logs its 403\n\nA metadata watch offered only the PartialObjectMetadata form, which an error cannot take.\nThe apiserver then writes the Status indented, and kube-rs reads watch bodies line by line.\nEach line became its own serde error, with the status code lost.\nMetadata requests now also accept plain JSON, as client-go's do.",
          "timestamp": "2026-11-13T00:08:15+01:00",
          "tree_id": "3c3435d91b875f6776ed60c48d96907e6081e445",
          "url": "https://github.com/epheo/portail/commit/4ca08f0dfb02869c03b5059fb5fab5776f25523d"
        },
        "date": 1794526673501,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 467,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 115,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 106,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 41,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 78,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 286310,
            "range": "± 10608",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 71,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 90,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 88,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 91,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 119,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 121,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 122,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 195,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 253,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 35,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 284,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 48,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 88,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 258,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 48,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 88,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 258,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 38,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 63,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 124,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 183,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 326,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 586,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 48,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 49,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 48,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 49,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 49,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 49,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 48,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 43,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 50,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 61,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 55,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 55,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 4,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 9,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 72,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 5,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 62,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 62,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 41,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 45,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 41,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 52,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 50,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 76,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 31,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 94,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 5,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 129,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 48,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 473,
            "range": "± 143",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 67,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 48,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 50,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1064519,
            "range": "± 23594",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 14,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d0849413e54423d83d6a4da02f8f838bae3c2d56",
          "message": "Release v0.3.0 (#43)",
          "timestamp": "2026-11-13T00:34:44+01:00",
          "tree_id": "51d7685092d2826c9985604cfcde01c67e38b8a0",
          "url": "https://github.com/epheo/portail/commit/d0849413e54423d83d6a4da02f8f838bae3c2d56"
        },
        "date": 1794528512133,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 619,
            "range": "± 30",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 150,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 137,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 51,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 90,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 406406,
            "range": "± 20030",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 88,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 118,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 116,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 119,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 157,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 158,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 156,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 281,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 353,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 32,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 411,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 57,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 125,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 345,
            "range": "± 32",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 57,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 125,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 344,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 40,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 87,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 161,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 229,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 376,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 641,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 65,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 65,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 65,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 72,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 65,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 65,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 73,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 59,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 74,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 96,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 73,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 74,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 4,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 94,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 82,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 82,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 56,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 56,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 58,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 58,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 71,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 44,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 38,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 64,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 95,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 125,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 144,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 55,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 481,
            "range": "± 57",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 87,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 61,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 40,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 67,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1167660,
            "range": "± 41063",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "44371dca7730ae6c8d9ee20d27054e42c2fb3c4c",
          "message": "CI: two kube advisories that do not apply; the openssl-tls connector is banned (#46)\n\ncargo-deny failed on main: both advisories were published after v0.3.0.\n\n* RUSTSEC-2026-0600\n\nkube-client's openssl-tls connector trusts OpenSSL's default CA store on top of the cluster CA.\nportail builds kube-client with rustls-tls alone, so that connector is not compiled.\nkube 2 has no fix; 5.2 does, and comes with the gateway-api crate upgrade.\nA feature ban fails the check if openssl-tls ever enters the build, so the ignore cannot outlive its reason.\n\n* RUSTSEC-2026-0543\n\nchrono is unmaintained, with no known vulnerability.\nk8s-openapi 0.26 and kube 2 pull it in; kube 4 and later use jiff, so the kube upgrade ends this entry too.\n\nAssisted by LLM",
          "timestamp": "2026-11-27T17:39:02+01:00",
          "tree_id": "97f08b069cfc0e04d890479004a232abcca8211c",
          "url": "https://github.com/epheo/portail/commit/44371dca7730ae6c8d9ee20d27054e42c2fb3c4c"
        },
        "date": 1795799533504,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 628,
            "range": "± 37",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 141,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 138,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 51,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 89,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 378898,
            "range": "± 18496",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 89,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 119,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 115,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 118,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 156,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 155,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 155,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 285,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 362,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 352,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 57,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 123,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 345,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 57,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 122,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 346,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 39,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 86,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 159,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 233,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 377,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 645,
            "range": "± 45",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 71,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 72,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 71,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 74,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 73,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 72,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 76,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 62,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 78,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 99,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 78,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 78,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 4,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 86,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 85,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 85,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 54,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 57,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 58,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 58,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 72,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 44,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 37,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 64,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 94,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 38,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 126,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 146,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 48,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 439,
            "range": "± 75",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 86,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 61,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 40,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 67,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1047646,
            "range": "± 52231",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "6d819dca9507f264ee881b7b95cbadc91ded41b2",
          "message": "Benches: TLS, HTTP/2 and bulk relay scenarios; proxy CPU per request (#44)\n\nproxy_throughput covered plaintext HTTP/1.1 only, and compared by req/s, which the load generator bounds.\nNothing measured TLS, the HTTP/2 bridge or the L4 relay, so their cost was a belief.\n\n* proxy_throughput: new scenarios\n\ntls_h1: HTTP/1.1 over a terminated TLS listener.\nh2_64x1, h2_8x8, h2_1x64: HTTP/2 as connections x streams, since one stream per connection and one busy connection stress different code.\nbulk_direct, bulk_tcp, bulk_upgrade: bytes through a TCP route and through an upgrade tunnel, against the source read directly.\nPT_ONLY picks scenarios by name.\n\n* proxy_throughput: proxy CPU per request\n\nEvery proxy scenario prints the proxy's user and system CPU per request, or per GiB, and its peak RSS, read from /proc.\nThe load generator bounds it less than it bounds req/s; read it beside the req/s on the line above.\nIt compares only within one CPU layout: PT_PROXY_CPUS and PT_BACKEND_CPUS pin the children.\nA churn exchange that does not answer 200 now counts as an error.\n\n* Allocation tests: per request on an open connection\n\nPlain HTTP/1.1 allocates nothing per request, TLS twice, and HTTP/2 through the bridge at most 20 times.\nEach is the difference between a 100 and a 300 request connection, so setup cancels out.\nThe counts are whole, over 200 requests, with four allowed for what a TLS connection pays once at a window's edge; plain stays exact.\nThe window must see a connection: every ceiling would also hold on a thread the proxy never ran on.\nThe HTTP/2 ceiling is the bridge's cost today: one to lower, never to raise.\n\nAssisted by LLM",
          "timestamp": "2026-11-27T18:03:32+01:00",
          "tree_id": "d8f0509541673f9beac00c3c2c29113b4dd2e74f",
          "url": "https://github.com/epheo/portail/commit/6d819dca9507f264ee881b7b95cbadc91ded41b2"
        },
        "date": 1795800801472,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 479,
            "range": "± 29",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 112,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 105,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 39,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 69,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 283538,
            "range": "± 7496",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 69,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 90,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 86,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 88,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 117,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 117,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 118,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 197,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 252,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 266,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 45,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 96,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 267,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 45,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 96,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 265,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 35,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 71,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 136,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 195,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 337,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 598,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 51,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 51,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 51,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 51,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 52,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 51,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 51,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 44,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 55,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 69,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 55,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 55,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 4,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 70,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 5,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 69,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 69,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 43,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 41,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 52,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 30,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 51,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 76,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 94,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 5,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 113,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 385,
            "range": "± 125",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 69,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 48,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 51,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 952073,
            "range": "± 23124",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 14,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c70741a192c72d14af9b0f015cd420c93f7f7c2a",
          "message": "Benches: the gate counts instructions retired, not wall time (#45)\n\nCode placement alone moved wall time by up to 24% on byte-identical code; it moves no instruction.\nbenches/common: a criterion Measurement over perf_event_open, the measuring thread's user-space instructions, under BENCH_MEASURE=instructions.\nbench-gate.sh counts instructions by default; BENCH_GATE_MEASURE=time keeps wall time where no PMU is readable.\n1.10x + 2 inst: 66 of 72 benches never moved by one instruction between processes, and an edit off the measured path moved 11 by up to 4.7% (fat LTO re-decides inlining).\nroute_table_creation and parse_malformed_request settle at a level set per process: skipped in instruction mode.\nparsing_bench black-boxes its input and a reference to the result, no longer the 192-byte Result by value.\nThe baseline file is per unit: re-record with make bench-baseline.\n\nAssisted by LLM",
          "timestamp": "2026-11-27T18:07:14+01:00",
          "tree_id": "4f36f18dbfd466679d0c718d4f7e4672081392ad",
          "url": "https://github.com/epheo/portail/commit/c70741a192c72d14af9b0f015cd420c93f7f7c2a"
        },
        "date": 1795801454174,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 624,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 142,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 136,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 62,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 94,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 363560,
            "range": "± 17471",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 85,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 112,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 107,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 118,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 151,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 150,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 158,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 252,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 313,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 33,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 325,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 59,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 133,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 372,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 60,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 132,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 372,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 25,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 88,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 156,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 243,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 440,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 809,
            "range": "± 26",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 68,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 70,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 68,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 67,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 70,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 70,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 67,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 61,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 71,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 84,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 75,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 76,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 90,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 89,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 88,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 39,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 48,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 58,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 41,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 35,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 53,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 93,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 40,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 125,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 19,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 206,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 571,
            "range": "± 98",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 60,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 57,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 35,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 63,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1560713,
            "range": "± 77945",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "82cd596784a8699cc860936865d0ee2004e674dd",
          "message": "Data plane: the listening socket carries TCP_NODELAY, so HTTP/2 connections get it (#48)\n\nAn HTTP/2 connection never got TCP_NODELAY: the h1 engine and the passthrough path each set it on their own connections, and the h2 bridge did not.\nh2 writes a reply as several small frames, and Nagle held the later ones for the client's delayed ACK: 8 connections of 8 streams ran at 33k req/s with a 41.6 ms p99.\n\nThe listening socket now carries the option, as it carries the keepalive, and Linux copies both to every socket it accepts.\nNo path can miss it, and accepting costs one setsockopt less.\nThe first accepted socket says whether the kernel copied them: when it lacks either, every socket gets both set one by one, as on a listener that never carried them.\nConnection::set_nodelay had no caller left.\n\nMeasured with the proxy on 2 cores, two rounds each:\nh2, 8 connections x 8 streams: 33k and 27k req/s to 197k and 198k; p99 41.6 ms to 0.53 ms; proxy CPU per request 8.7-8.9us to 7.5-7.6us.\nh2, 1 connection x 64 streams: 117k and 120k req/s to 176k and 178k; worst latency 42 ms to 11 ms.\nChurn: proxy CPU per connection 21.9us to 21.2us with the per-connection pool, 12.9us to 12.4us with the process-wide one.\nHTTP/1.1, plain and over TLS: unchanged.\n\nAssisted by LLM",
          "timestamp": "2026-11-27T19:08:20+01:00",
          "tree_id": "26914a47e6579f1faaef20bf69d69b6da7d078be",
          "url": "https://github.com/epheo/portail/commit/82cd596784a8699cc860936865d0ee2004e674dd"
        },
        "date": 1795804343174,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 358,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 77,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 81,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 27,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 47,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 211714,
            "range": "± 10736",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 51,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 66,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 63,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 62,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 80,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 90,
            "range": "± 30",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 94,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 144,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 190,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 24,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 205,
            "range": "± 37",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 29,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 67,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 195,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 29,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 67,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 204,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 18,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 44,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 97,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 175,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 320,
            "range": "± 25",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 611,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 34,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 33,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 33,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 34,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 33,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 33,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 32,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 28,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 33,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 41,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 37,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 35,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 7,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 9,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 45,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 8,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 47,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 47,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 28,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 29,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 29,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 40,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 22,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 18,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 34,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 61,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 35,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 72,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 7,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 141,
            "range": "± 27",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 26,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 332,
            "range": "± 43",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 45,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 33,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 20,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 36,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 850672,
            "range": "± 28568",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 7,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 0,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4e742ae82ed2add4e3ac55ce2bbce409316375e8",
          "message": "Controller: kube 5.2, k8s-openapi 0.29, gateway-api 0.23; every watch keeps its version (#49)\n\nkube 5.2 carries the fix for RUSTSEC-2026-0600, and gateway-api 0.23 needs exactly kube 5 and k8s-openapi 0.29.\nTypes take 0.23's names (HTTPRoute to HttpRoute and the like); TLSRoute stays v1alpha3, TCP/UDPRoute v1alpha2, ReferenceGrant v1beta1, each import naming its version module.\nThe client keeps kube 2's 295 s read timeout and no client-side retry: kube 4 dropped the first and turned the second on.\nchrono gives way to jiff; tests pin the wire form of a condition's time, checked against the clock, and of the Lease's.\ncrd_yaml_of restores the int-or-string branch types kube-core 5 strips; the GatewayParameters CRD drops an empty subresources.\nk8s-openapi 0.29 starts at v1_33; every API portail calls is GA since before 1.28.\ndeny.toml: both kube advisory ignores go, the openssl-tls ban stays; a wasm32-only root list gets a one-crate license exception.\nNo crate the data plane shares moved in the lockfile.\n\nAssisted by LLM",
          "timestamp": "2026-11-27T19:10:44+01:00",
          "tree_id": "2a0f5aaac84a0f3fe3b46e8d10155c76e6fcac25",
          "url": "https://github.com/epheo/portail/commit/4e742ae82ed2add4e3ac55ce2bbce409316375e8"
        },
        "date": 1795804990288,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 626,
            "range": "± 61",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 141,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 132,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 55,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 93,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 372542,
            "range": "± 25301",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 93,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 121,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 116,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 125,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 155,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 168,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 176,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 287,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 362,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 380,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 56,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 125,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 365,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 56,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 125,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 364,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 26,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 80,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 154,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 223,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 365,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 635,
            "range": "± 30",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 62,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 62,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 62,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 61,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 62,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 62,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 61,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 54,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 64,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 78,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 72,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 70,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 88,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 83,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 83,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 56,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 58,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 57,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 56,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 68,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 46,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 40,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 66,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 101,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 126,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 8,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 147,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 50,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 433,
            "range": "± 67",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 86,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 62,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 40,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 69,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1032476,
            "range": "± 39526",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d95df77d17ef36c8b161d4c7bca40d1a510c431b",
          "message": "Data plane: a refused request head allocates nothing (#50)\n\nThe parser answered an unparseable head with an anyhow error: one allocation and one free per refused request.\nIts only caller logs the error at debug, which release builds compile out, then answers 400.\nThe client picks how many it sends.\n\nHeadError is a static enum and a std error, so a refusal costs no allocation.\nA Host that is not UTF-8 folds into the Host refusal: split_host admits ASCII only, so it cannot occur.\n\nInstructions per iteration, whole runs of parsing_bench, every run of a side the same:\na refused head 392 to 198; valid heads 853 to 848, 1,860 to 1,810 and 5,018 to 4,820.\nmain also read 664 for the refused head when glibc's bin for that size was in a bad state: the count no longer depends on the allocator, which is what made the bench gate skip it.\n\nAssisted by LLM",
          "timestamp": "2026-11-27T19:26:44+01:00",
          "tree_id": "573b329ca5e0ab567ddc5dd18561b671310895bd",
          "url": "https://github.com/epheo/portail/commit/d95df77d17ef36c8b161d4c7bca40d1a510c431b"
        },
        "date": 1795805754019,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 436,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 96,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 93,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 38,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 70,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 247742,
            "range": "± 6994",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 60,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 79,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 75,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 79,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 116,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 117,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 121,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 192,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 252,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 25,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 257,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 42,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 97,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 302,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 42,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 97,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 302,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 9,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 64,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 136,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 210,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 343,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 618,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 48,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 50,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 49,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 50,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 50,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 50,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 48,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 42,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 52,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 76,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 54,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 53,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 8,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 69,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 4,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 67,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 66,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 29,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 44,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 20,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 40,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 69,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 94,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 9,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 150,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 366,
            "range": "± 49",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 46,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 22,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 40,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 993346,
            "range": "± 16611",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 0,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 9,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 0,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "92e45299d8c2b6c5e219ef8c6236fc050d2259e2",
          "message": "Controller: TLS, TCP and UDP routes watched at v1; conformance against Gateway API v1.7.0 (#51)\n\nTLSRoute, TCPRoute and UDPRoute are watched at v1. ReferenceGrant stays v1beta1, which every bundle from v1.4.1 to v1.7.0 serves.\nCRD bundles before v1.5.1 (TLSRoute) and v1.6 (TCPRoute, UDPRoute) do not serve v1: install Gateway API v1.7.0 before running this build, or those three kinds wait for their CRD.\nA cluster that does not serve one keeps its HTTPRoutes and the kinds it does serve, logs one warn line per missing kind, and starts the watch when the CRD appears, without a restart.\n\nStatus, as v1.7.0 asks:\nA TLS listener in Terminate mode, which portail does not serve, is Accepted=False with reason UnsupportedValue and lists no route kind.\nsupportedKinds lists only the kind a listener's protocol takes: one rule, route_kind_for_protocol, now serves attachment, validation and status.\nA newer TCP or UDP route on a listener an older one holds is Accepted and counted in attachedRoutes, gets no data-plane config, and its message says it gets no traffic: GEP-2644 and GEP-2645 require both, and the conformance tests assert both.\n\nHarness: sigs.k8s.io/gateway-api v1.7.0, Go from conformance/go.mod, the report directory created before the suite writes into it.\nConformance v1.7.0 passes: GATEWAY-HTTP core 40 and extended 24, GATEWAY-TLS core 21 and extended 1.\n\nNo PROTOCOL bump, no data-plane source change.\n\nAssisted by LLM",
          "timestamp": "2026-11-27T19:48:14+01:00",
          "tree_id": "008ccdfa09dea7759b973003b00a35485689ac7e",
          "url": "https://github.com/epheo/portail/commit/92e45299d8c2b6c5e219ef8c6236fc050d2259e2"
        },
        "date": 1795807161940,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 666,
            "range": "± 41",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 148,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 134,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 52,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 96,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 383476,
            "range": "± 10449",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 97,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 119,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 115,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 122,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 192,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 211,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 211,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 320,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 403,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 33,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 412,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 58,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 123,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 353,
            "range": "± 44",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 58,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 123,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 352,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 13,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 83,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 162,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 230,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 370,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 645,
            "range": "± 36",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 64,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 64,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 64,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 63,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 65,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 64,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 63,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 54,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 67,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 87,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 69,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 68,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 91,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 84,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 84,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 56,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 58,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 58,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 56,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 68,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 37,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 66,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 102,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 126,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 8,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 143,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 49,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 612,
            "range": "± 191",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 90,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 62,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 40,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 68,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1125280,
            "range": "± 55146",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "427d6ad803eeac70e06e81970583dab5f8d92500",
          "message": "Data plane: one relay for TCP routes, passthrough and upgrade tunnels; it reads up to 64 KiB (#52)\n\nAn upgraded tunnel went through tokio's copy_bidirectional, and TCP routes and TLS passthrough through relay_l4.\nOnly the second bounds a half-closed connection: once its client had finished, an upgrade tunnel whose backend never closed pinned its task and both fds forever.\nBoth now use relay_l4, and idleBodyTimeout bounds a tunnel once one direction has closed.\n\nThe relay read the clock twice per chunk for that bound, 4 ms of CPU per GiB.\nIt now counts steps, and a half-closed direction ends after a whole idle window without one: one to two budgets after the last step, never early.\nEvery partial write counts, so a slow receiver that still takes bytes is not cut.\n\nA direction starts on 8 KiB and doubles up to 64 KiB while reads fill the buffer and the other side takes each whole.\nBulk to a fast receiver grows at once; a chat never does; a receiver slower than its sender stops where its socket does.\nA grown buffer goes back to 8 KiB on a read that would have fitted it, and once it has waited one second for bytes: the default data-plane limit is 256Mi, and a pod holds thousands of tunnels.\nThe clock is read only when a grown read has to wait.\n\nMeasured with the proxy on 2 cores, three alternating rounds, 8 connections of bulk:\nTCP route: 43 Gbit/s and 227 ms of proxy CPU per GiB, to 109 Gbit/s and 100 ms.\nUpgrade tunnel: 44 Gbit/s and 220 ms per GiB, to 109 Gbit/s and 98 ms.\nEcho of 128-byte messages on 64 connections, the new echo_tcp scenario: 2.47us of proxy CPU per message to 2.42us, p99 unchanged.\nHTTP/1.1: unchanged.\n\nAssisted by LLM",
          "timestamp": "2026-11-27T20:22:58+01:00",
          "tree_id": "928611d573926fc8f5bc332f986279c8203b48c1",
          "url": "https://github.com/epheo/portail/commit/427d6ad803eeac70e06e81970583dab5f8d92500"
        },
        "date": 1795808812899,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 325,
            "range": "± 54",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 73,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 70,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 25,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 47,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 193713,
            "range": "± 14683",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 49,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 63,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 61,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 61,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 82,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 84,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 88,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 136,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 195,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 23,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 9,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 197,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 29,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 67,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 194,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 29,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 66,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 191,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 43,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 81,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 137,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 246,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 449,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 32,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 33,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 32,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 33,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 33,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 33,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 32,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 27,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 34,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 43,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 35,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 35,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 9,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 42,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 7,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 45,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 45,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 26,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 27,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 26,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 20,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 31,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 57,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 69,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 140,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 26,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 291,
            "range": "± 65",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 42,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 19,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 33,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 728377,
            "range": "± 115630",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 8,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 0,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "68a42e3ce762512e6203a4703142adf8e27794d2",
          "message": "Benches: the gate measures parse_malformed_request again (#55)\n\nIts count settled at 392 or 664 instructions by process: glibc's allocator state for the 72 bytes of the anyhow error the parser built on every refusal.\n#50 made the refusal allocate nothing: six whole runs of parsing_bench on main all read 198.\n\nroute_table_creation stays skipped, and its comment gives the cause: its allocations are past glibc's tcache, whose state the earlier benches leave.\nNo allocator tunable goes into the gate: raising tcache_max steadies it but spreads add_http_route by up to 11% between processes.\n\nAssisted by LLM",
          "timestamp": "2026-11-27T20:29:35+01:00",
          "tree_id": "2a4434a2bd0daa5f647cebec80ad5ab02fd1cebc",
          "url": "https://github.com/epheo/portail/commit/68a42e3ce762512e6203a4703142adf8e27794d2"
        },
        "date": 1795809279162,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 355,
            "range": "± 78",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 79,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 74,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 28,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 49,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 204469,
            "range": "± 10221",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 52,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 67,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 65,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 65,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 86,
            "range": "± 36",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 89,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 92,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 139,
            "range": "± 29",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 208,
            "range": "± 40",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 24,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 10,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 220,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 30,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 66,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 201,
            "range": "± 33",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 31,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 67,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 204,
            "range": "± 65",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 45,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 84,
            "range": "± 28",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 143,
            "range": "± 55",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 262,
            "range": "± 79",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 484,
            "range": "± 168",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 35,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 35,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 34,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 35,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 35,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 34,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 35,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 28,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 36,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 44,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 38,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 37,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 7,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 45,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 7,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 47,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 48,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 28,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 29,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 30,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 28,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 39,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 22,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 18,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 61,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 34,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 72,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 7,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 145,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 370,
            "range": "± 128",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 21,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 36,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 781510,
            "range": "± 81625",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 8,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 0,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "9351e791debb16ee0dbfbc71d8e4e9570203cdd6",
          "message": "Data plane: terminated bytes never reach a TCP route (#53)\n\nA connection the proxy terminated TLS for is an HTTPS listener's.\nTwo paths could still hand its plaintext to a TCP route on the same port: bytes that are not HTTP, and a port with a TCP route and no HTTP route, which relays before the client speaks.\nNeither asked whether the connection was terminated.\n\nBoth now do: analyze_request closes on terminated bytes that are not HTTP, and handle_connection serves a terminated connection as HTTP whatever the port's TCP route.\nNo listener kind needs the old path: a TLS listener in Terminate mode is not served.\nA file config cannot put HTTPS and TCP on one port, and the controller marks it a conflict, so this guards the data plane's own invariant against a snapshot that would.\n\nAssisted by LLM",
          "timestamp": "2026-11-27T20:37:50+01:00",
          "tree_id": "2c814217b769565268295602cac3fe9f75a31178",
          "url": "https://github.com/epheo/portail/commit/9351e791debb16ee0dbfbc71d8e4e9570203cdd6"
        },
        "date": 1795810321883,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 624,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 144,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 132,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 50,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 85,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 365110,
            "range": "± 21572",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 93,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 117,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 113,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 125,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 177,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 191,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 195,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 313,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 368,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 36,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 387,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 57,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 122,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 351,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 57,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 122,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 350,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 13,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 81,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 160,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 228,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 368,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 639,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 63,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 64,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 63,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 64,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 65,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 64,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 63,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 54,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 67,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 86,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 68,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 67,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 90,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 83,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 83,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 56,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 57,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 58,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 54,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 69,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 38,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 64,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 100,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 127,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 7,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 142,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 50,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 437,
            "range": "± 66",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 87,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 63,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 40,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 67,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1049413,
            "range": "± 27002",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b6aae5c6110719cf970aba472b73f2f650f3579c",
          "message": "Data plane: L4 backend failures are counted, and a passthrough miss is logged (#54)\n\nA TCP route or a TLS passthrough connection whose backend refused closed its client and returned an error the accept task dropped.\nNo connect-error counter moved: an operator saw health's \"failure #N\" lines, without the cause, and nothing in /metrics.\nA passthrough SNI no route takes formatted an error per connection, also dropped: nothing was logged at all.\n\nRaw TCP has no status to answer with, so the counters and the log are all there is.\nA failed connect, or a backend that takes no first byte, now counts in the listener's and the backend's upstream_connect_errors and upstream_send_errors, as an HTTP backend does, the backend named by address.\nIts cause is logged once per window: the client picks how often it connects.\nA passthrough miss is logged as the L4 path logs its own, throttled, and no longer allocates.\nA first-byte failure records a health failure, as the HTTP path's send failure does.\n\nhandle_tls_passthrough lets go of the route table before the relay: held across it, every open connection kept the table it started under alive.\nThe metric HELP texts say what the backend label is: an address, or a TLS server name and port.\ndocs: a half-closed relay ends after one to two idleBodyTimeout without progress.\n\nAssisted by LLM",
          "timestamp": "2026-11-27T21:09:49+01:00",
          "tree_id": "72d4d85d2efb9f7bb3837c906caf65aa89f8afba",
          "url": "https://github.com/epheo/portail/commit/b6aae5c6110719cf970aba472b73f2f650f3579c"
        },
        "date": 1795812227821,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 608,
            "range": "± 25",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 136,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 131,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 54,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 87,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 351577,
            "range": "± 24441",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 89,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 112,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 111,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 119,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 168,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 181,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 182,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 290,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 397,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 33,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 396,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 57,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 121,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 350,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 57,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 121,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 350,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 13,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 81,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 162,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 228,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 367,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 642,
            "range": "± 31",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 63,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 64,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 63,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 66,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 65,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 64,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 63,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 54,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 67,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 86,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 68,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 67,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 93,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 83,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 83,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 56,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 57,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 58,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 54,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 70,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 64,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 99,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 42,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 124,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 8,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 144,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 50,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 442,
            "range": "± 70",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 88,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 62,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 40,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 68,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1048969,
            "range": "± 80209",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "a26ac30469a3f9a62767b6a388f4e9b85b2e1cc9",
          "message": "Controller: every reconcile pass is timed; a kind bench measures what each watched change costs (#56)\n\nportail_controller_reconcile_duration_seconds times every Gateway reconcile pass, whatever ends it.\nIts count is the number of passes: the published-or-written and skipped counters miss a rejected translation, a failed status write, a Gateway deleted mid-pass and the early exit.\n\nconformance/controller_bench_test.go, under CONTROLLER_BENCH=1, measures on kind what each watched change costs, with one Managed Gateway among N.\nA, passes per unrelated event at 1, 10 and 50 Gateways: Service, Namespace label, ReferenceGrant and GatewayParameters each cost exactly N; Secret, another Gateway's HTTPRoute and RateLimitPolicy cost 0; a control row with no event reads 0.\nB, edit to served: a route edit takes 1.016 s at p50, flat in N, of which about 1.00 s is the 1 s debounce; pass, sync and apply are under 20 ms.\nA created Service takes 1.02 s at p50 and 1.31 s at p95: the tail is a ClusterIP kube-proxy had not programmed yet when portail first dialed it.\n\nNo behaviour change. The read-set index and the removal of the debounce follow, each measured the same way.\n\nAssisted by LLM",
          "timestamp": "2026-11-27T21:58:02+01:00",
          "tree_id": "b56382b675ed3b5f553f6cee82d7aa290c81e2bc",
          "url": "https://github.com/epheo/portail/commit/a26ac30469a3f9a62767b6a388f4e9b85b2e1cc9"
        },
        "date": 1795814885754,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 606,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 135,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 131,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 53,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 87,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 385726,
            "range": "± 25292",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 87,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 112,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 111,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 120,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 168,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 181,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 184,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 299,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 397,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 33,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 397,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 57,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 121,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 350,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 57,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 122,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 350,
            "range": "± 40",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 13,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 81,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 160,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 228,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 377,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 639,
            "range": "± 27",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 63,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 64,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 63,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 65,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 65,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 64,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 63,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 54,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 67,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 86,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 68,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 67,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 95,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 83,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 83,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 56,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 57,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 58,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 54,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 70,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 43,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 37,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 65,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 100,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 124,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 8,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 141,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 50,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 431,
            "range": "± 56",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 88,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 62,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 67,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1065179,
            "range": "± 51419",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "03575e132b1ecff922c7edb9485311aaffa669ea",
          "message": "Data plane: worker.rs sheds its leaves: relay, deadline, upstream/response, http1/reply (#58)\n\nFour pure moves out of src/proxy/worker.rs, which goes from 7,064 to 5,697 lines, and one rename. No line of logic changes.\n\n* src/proxy/relay.rs: TLS passthrough, the TCP relay, its buffer policy and the buffer's test.\n* src/proxy/deadline.rs: idle_opt, progress, idle_guarded, clamp_to_deadline, deadline_after, within.\n* src/proxy/upstream/response.rs: a backend's response head, read, scanned, parsed and framed, with its 11 tests. The scan and parse sat stranded between the two test modules; the h2 bridge and the header filters already imported them.\n* src/proxy/http1/reply.rs: the proxy's own replies, their fixed forms and their 2 tests.\n* relay_l4 is relay::both_ways: it carries upgraded tunnels too.\n\nupstream/ is the backend side of an exchange, whatever the client speaks; http1/ is the side an HTTP/1.1 client speaks to. The native h2 path will stand on upstream/ beside http1/, so these lines move once.\n\nBeside the moved lines: use lines, visibility (pub(super) between siblings, pub(crate) across directories: ResponseFraming with its fields, HeadRead, the response head readers, the two reply senders, ConnectionState's client_done and close_after_reply), the h2 bridge and two doc comments naming the new modules, and module docs.\nA sorted multiset diff of trimmed lines, old files against new, shows nothing else for any of the four moves.\n\nChecks: the whole suite; five socket probes; 67 of 72 instruction counts identical and the other 5 the known drifters; the proxy bench equal within the spread between rounds on seven scenarios.\n\nAssisted by LLM",
          "timestamp": "2026-11-27T22:34:57+01:00",
          "tree_id": "70db9f5a9eca14954326dd03620c342e5be439e1",
          "url": "https://github.com/epheo/portail/commit/03575e132b1ecff922c7edb9485311aaffa669ea"
        },
        "date": 1795816948011,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 472,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 106,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 101,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 39,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 65,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 272039,
            "range": "± 11244",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 69,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 90,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 88,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 88,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 123,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 135,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 135,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 203,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 272,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 34,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 287,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 45,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 100,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 289,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 45,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 100,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 289,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 9,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 64,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 124,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 184,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 326,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 585,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 50,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 51,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 50,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 51,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 51,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 51,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 50,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 43,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 54,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 74,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 54,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 54,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 13,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 71,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 65,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 65,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 41,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 42,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 40,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 52,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 35,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 51,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 78,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 90,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 105,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 41,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 389,
            "range": "± 106",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 67,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 47,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 51,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 930039,
            "range": "± 28614",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 14,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "1687d343cbe02cef4444cc8462faaa864a4566d9",
          "message": "Data plane: worker.rs is gone: listener.rs, and the HTTP/1 engine as http1 (#59)\n\nStep 3b of the roadmap: the second of three pure-move steps. No behaviour change.\n\n- The accept loop moves to src/proxy/listener.rs: the per-connection config, the keepalive, the accept loop and its backoff, PROXY protocol's client address, the TLS dispatch.\n- What is left of worker.rs is the HTTP/1 engine alone: it becomes src/proxy/http1/mod.rs, next to its replies. worker.rs is gone.\n- udp_worker.rs is udp.rs.\n- Names: listener::serve, http1::serve, udp::serve, and ServeConfig for WorkerConfig. No doc says worker any more.\n\nChecked by a sorted multiset diff of trimmed lines per commit, the whole test suite, five socket probes, instruction counts (72 benches, 67 identical, none over the gate) and the proxy bench (within 2.5% of main on seven scenarios).\n\nAssisted by LLM",
          "timestamp": "2026-11-27T23:08:59+01:00",
          "tree_id": "d7927b1af3e4eb756700c58c3fe3101c3f6e2149",
          "url": "https://github.com/epheo/portail/commit/1687d343cbe02cef4444cc8462faaa864a4566d9"
        },
        "date": 1795818802820,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 341,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 75,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 70,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 28,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 45,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 194413,
            "range": "± 20612",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 47,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 61,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 62,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 62,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 82,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 86,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 89,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 146,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 195,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 23,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 9,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 206,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 29,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 64,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 192,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 29,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 64,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 198,
            "range": "± 39",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 43,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 81,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 135,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 248,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 450,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 33,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 32,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 31,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 33,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 32,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 32,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 32,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 26,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 42,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 35,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 36,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 7,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 9,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 43,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 7,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 44,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 46,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 29,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 28,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 27,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 39,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 31,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 60,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 79,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 7,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 132,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 25,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 326,
            "range": "± 67",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 42,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 19,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 34,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 857160,
            "range": "± 13762",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 7,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 0,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "78a5875f7593bb0ec834d0d87fb23beabe7b744c",
          "message": "Controller: a Service, Namespace, ReferenceGrant or GatewayParameters change wakes only the Gateways that read it (#57)\n\nRoadmap step 5b, the read-set index.\n\n- A pass reads the four stores only through Recorded<K> (src/kubernetes/reads.rs): get records the object, found or not; in_namespace records the namespace; a sweep records the kind.\n- The watches wake the Gateways whose last pass, or running pass so far, read the object. A Gateway with no pass yet wakes on anything; a failed pass adds its reads to the last set, a successful one replaces it.\n- A Service also wakes its owning Gateway. Service facts are resolved per routed backend, not by a sweep of every Service.\n- A pass that ends early leaves an empty set, safe only because each such end is followed by a wake of every Gateway: the caches' sync, the lease gained, a GatewayClass change. A test pins the standby case.\n\nBehaviour change: a refused backendRef's ClusterIP is no longer marked. Only the dial rules read the mark, and a rejecting backend is never dialed.\n\nMeasured on kind at 1, 10 and 50 Gateways: an unrelated event of these four kinds woke N Gateways and now wakes 0; an event on an object one Gateway reads wakes that one.\n\nAssisted by LLM",
          "timestamp": "2026-11-27T23:12:00+01:00",
          "tree_id": "588494e7f6603b5d9ccff6bfc775c99f1b5add18",
          "url": "https://github.com/epheo/portail/commit/78a5875f7593bb0ec834d0d87fb23beabe7b744c"
        },
        "date": 1795819330348,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 608,
            "range": "± 39",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 136,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 131,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 55,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 86,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 363118,
            "range": "± 16217",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 89,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 112,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 111,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 120,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 169,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 180,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 186,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 291,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 407,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 423,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 57,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 122,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 350,
            "range": "± 25",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 57,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 122,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 350,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 13,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 81,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 162,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 231,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 369,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 642,
            "range": "± 28",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 63,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 64,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 63,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 66,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 64,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 64,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 63,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 54,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 67,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 86,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 68,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 68,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 94,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 83,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 83,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 56,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 57,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 58,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 54,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 69,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 36,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 64,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 101,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 124,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 8,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 140,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 49,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 437,
            "range": "± 63",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 88,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 62,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 68,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1163961,
            "range": "± 16470",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f7390437a6a8855e512397d4c452604411335a85",
          "message": "Data plane: the HTTP/1 engine splits into the connection, the exchange, the backend connect and the bodies (#60)\n\nStep 3c of the roadmap, the code. Pure moves, no behaviour change.\n\n- connect_proxied and backend_metric_label to src/proxy/upstream/connect.rs: the two that take neither the client's connection nor its state.\n- The body relays to src/proxy/http1/body.rs.\n- connect_to_backend and what the client hears without a connection to src/proxy/http1/backend.rs.\n- One request's exchange to src/proxy/http1/exchange.rs.\n- http1/mod.rs keeps the connection: its state, the loop over requests, the sniff, the drain and the close.\n\nThe backend connect and the body relays answer or stream to the HTTP/1 client themselves, so they stay under http1/ until the native h2 path gives a neutral version its second user.\n\nChecked by a sorted multiset diff of trimmed lines per commit, the whole test suite, five socket probes, instruction counts (72 benches, 67 identical, none over the gate) and the proxy bench (six of seven scenarios within 1% of main before the split, the seventh within 2%).\n\nAssisted by LLM",
          "timestamp": "2026-11-28T00:25:23+01:00",
          "tree_id": "3b2915900bd6761f20eef9985cb9ce26f8c585aa",
          "url": "https://github.com/epheo/portail/commit/f7390437a6a8855e512397d4c452604411335a85"
        },
        "date": 1795823552534,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 473,
            "range": "± 25",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 106,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 101,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 65,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 272043,
            "range": "± 4060",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 69,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 90,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 88,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 88,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 123,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 130,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 134,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 202,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 263,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 281,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 45,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 100,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 289,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 45,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 100,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 289,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 10,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 64,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 124,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 184,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 326,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 585,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 50,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 51,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 50,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 51,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 51,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 51,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 50,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 43,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 54,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 69,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 54,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 54,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 70,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 66,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 65,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 40,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 52,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 52,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 80,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 90,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 112,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 360,
            "range": "± 82",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 69,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 48,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 51,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 899368,
            "range": "± 42950",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 14,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "3b3de701607154e8fb123c7762d0ee5f19a54c85",
          "message": "Data plane: a drain ends when its last connection does, not at the next half second (#62)\n\nThe drain polled a connection count every 500 ms, so a shutdown outlived its last connection by up to half a second, and logged the wait at each turn.\n\nThe count becomes a tokio-util TaskTracker: each connection's guard holds a token, and the drain closes the tracker and waits on it, within the same 30 s.\n\nMeasured on a standalone shutdown with one request in flight: the process was gone 115 to 464 ms after its last connection, and is now gone 1 to 3 ms after. A connection costs the same (churn: 21.3us of proxy CPU on main, 21.2us here).\n\nAssisted by LLM",
          "timestamp": "2026-11-28T00:42:36+01:00",
          "tree_id": "a8d7ac8c3e86e7074ef2dd0e36f3120e0a1800dd",
          "url": "https://github.com/epheo/portail/commit/3b3de701607154e8fb123c7762d0ee5f19a54c85"
        },
        "date": 1795824603813,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 473,
            "range": "± 40",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 107,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 101,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 40,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 65,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 271995,
            "range": "± 10710",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 69,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 90,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 88,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 88,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 123,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 131,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 134,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 200,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 265,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 34,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 284,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 45,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 99,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 290,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 45,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 100,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 289,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 9,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 64,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 124,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 184,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 326,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 586,
            "range": "± 27",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 50,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 51,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 50,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 50,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 51,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 51,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 51,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 43,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 54,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 69,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 54,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 54,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 71,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 65,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 65,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 41,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 42,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 40,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 52,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 53,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 78,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 90,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 111,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 40,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 350,
            "range": "± 67",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 68,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 47,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 30,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 51,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 910197,
            "range": "± 73912",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 14,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "113f05afe553e483ed892ef69bd2a351c1ce49f2",
          "message": "Tests: the HTTP/1 engine's tests move next to what they pin, on a shared testkit (#61)\n\nStep 3c of the roadmap, the tests. Test code only: the release binary is byte for byte main's.\n\n- The 32 helpers that tests of several files use move to src/proxy/testkit.rs.\n- Each test goes to the file of what it pins: 6 to listener.rs, 1 to relay.rs, 4 to http1/backend.rs, 7 to http1/body.rs, 29 to http1/exchange.rs. 39 stay in http1/mod.rs, whose test module is now tests.\n- The tests that reach the relay through the engine on a TCP-only port set the engine's own state, and stay with it until that dispatch moves to the listener.\n- Two listener tests build their context without an engine state, the one edit that is not a move.\n- Private again: carries_client_options, serve_tls_connection, backend_conn_poolable, send_request_with_retry.\n\nChecked by a sorted multiset diff of trimmed lines per commit, the unit tests after every commit with none lost or doubled, the whole suite, and the release build's SHA-256, equal to main's with the library rebuilt on both sides.\n\nAssisted by LLM",
          "timestamp": "2026-11-28T01:18:58+01:00",
          "tree_id": "b35892f1fab570896f70d4333b3df35eeb5fdfa7",
          "url": "https://github.com/epheo/portail/commit/113f05afe553e483ed892ef69bd2a351c1ce49f2"
        },
        "date": 1795827210692,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 583,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 139,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 129,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 63,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 97,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 340828,
            "range": "± 9615",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 89,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 109,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 108,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 115,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 161,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 162,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 162,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 265,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 336,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 348,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 62,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 128,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 392,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 62,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 128,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 392,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 13,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 91,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 156,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 242,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 450,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 809,
            "range": "± 25",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 68,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 71,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 69,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 67,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 70,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 72,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 69,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 60,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 73,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 93,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 78,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 77,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 91,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 88,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 89,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 39,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 42,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 41,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 45,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 59,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 38,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 53,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 93,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 50,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 128,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 19,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 208,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 45,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 655,
            "range": "± 122",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 61,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 61,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 33,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 60,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1675475,
            "range": "± 23704",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "11d06502cf9941ae992e3e60af394df2cdcf0bfb",
          "message": "Controller: no debounce; a burst on one Gateway is bounded by its pass in flight (#63)\n\nRoadmap step 5b, the last part: the controller's 1 s debounce goes.\n\n- A change is translated on its first event; nothing waits on a timer before it.\n- A burst is bounded by work in flight: kube-runtime runs one pass of a Gateway at a time and holds one rerun at most.\n\nMeasured on kind at 1, 10 and 50 Gateways:\n\n- A route edit is served in 17 ms at the median (30 ms at 50 Gateways) where it took 1.015 s.\n- A new Service is served after about 1.06 s either way: kube-proxy's own one-second sync.\n- 50 events of one Service in a second cost 50 passes of 0.2 to 0.35 ms each, 100 when each publishes. The data plane applied all 50 versions and a route the burst never touched answered every poll, the worst in 3 ms.\n\nThe bench harness no longer runs under client-go's default limiter (5 requests a second), which had held its timed applies for 200 ms.\n\nAssisted by LLM",
          "timestamp": "2026-11-28T01:40:06+01:00",
          "tree_id": "3b6d27e79e85e24f5350644e89321ee468edfccb",
          "url": "https://github.com/epheo/portail/commit/11d06502cf9941ae992e3e60af394df2cdcf0bfb"
        },
        "date": 1795828022038,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 399,
            "range": "± 33",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 90,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 85,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 37,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 63,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 222505,
            "range": "± 5983",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 58,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 74,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 72,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 74,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 108,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 111,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 112,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 182,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 247,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 24,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 252,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 43,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 90,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 280,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 39,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 90,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 284,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 9,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 59,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 130,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 208,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 337,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 606,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 46,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 47,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 46,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 43,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 47,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 47,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 44,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 38,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 49,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 69,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 49,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 50,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 7,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 64,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 4,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 63,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 63,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 32,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 42,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 24,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 20,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 66,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 83,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 9,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 143,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 31,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 381,
            "range": "± 38",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 44,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 34,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 20,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 37,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1003714,
            "range": "± 60222",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 0,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 8,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 0,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "932c79de0026be08da87e7b5540669a98097bc14",
          "message": "Data plane: an ejected backend is probed after 100 ms, not 10 s, and a flapping one waits longer each time (#65)\n\nA backend that failed three connects was ejected, and first probed 10 s later, whatever the outage: one back after 300 ms sat out 9.7 s.\n\n- The first probe comes 100 ms after the ejection and each failed one doubles the wait, up to the same 5 minutes. A backend is back within about the time it was away.\n- A backend ejected again sooner after its last recovery than that recovery took is flapping. Its wait carries on doubling from the last one instead of starting over, so each flap costs fewer requests than the one before.\n\nMeasured, one route over two backends: back in rotation 0.01 to 0.51 s after gaps of 50 ms to 3 s (was 9.70 s after 300 ms); a backend flapping every 2 s costs 15, 3, 0, 3 failed requests a minute over four minutes (was 15 every minute).\n\nBehaviour change: a backend that keeps failing is probed 11 times in its first 5 minutes where it was probed 4 times, and a flapping one is ejected for longer and longer, up to 5 minutes. Rules with a single backend are not affected.\n\nAssisted by LLM",
          "timestamp": "2026-11-28T01:48:54+01:00",
          "tree_id": "01c1f2d2d49a73b7ec0e4e7f3901b7bbf835adfc",
          "url": "https://github.com/epheo/portail/commit/932c79de0026be08da87e7b5540669a98097bc14"
        },
        "date": 1795828379143,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 323,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 71,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 73,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 28,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 45,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 202074,
            "range": "± 28288",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 48,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 61,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 59,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 60,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 81,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 91,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 90,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 135,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 189,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 23,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 9,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 198,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 29,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 65,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 195,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 29,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 63,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 189,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 43,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 81,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 139,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 242,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 441,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 32,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 33,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 34,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 32,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 32,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 34,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 34,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 28,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 35,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 44,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 36,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 36,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 7,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 44,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 46,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 44,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 29,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 29,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 28,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 22,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 18,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 34,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 61,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 85,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 7,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 138,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 29,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 309,
            "range": "± 28",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 45,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 33,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 20,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 736072,
            "range": "± 57489",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 7,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 0,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "959c7475b4e8dcfd098f1c8a5ef4afc073828180",
          "message": "Tests: the controller stub holds its port for life, and stops listening when told (#64)\n\nThe root cause of the flaky serves_a_snapshot_and_reports_its_binds (\"controller stub: ... stays taken\"). Test code only.\n\nThe stub picked a port by binding it, released it, and bound it again at up(). In between, another test's outgoing connection could take it as its local port, and the stub's bind then failed for as long as that connection lived.\n\n- One socket stays bound to the address for the stub's life, never listening: a connect is refused while the stub is down, and nothing else can take the port. Each up() listens on a second socket beside it (SO_REUSEPORT).\n- go_down() waits for the accept loop instead of polling by binding, and the loop shuts its listener down rather than leaving it to the drop: a data plane another test is forking holds a copy of the socket until it execs, and it listened on until then.\n- Both sleep-and-retry loops are gone.\n\nAssisted by LLM",
          "timestamp": "2026-11-28T01:48:50+01:00",
          "tree_id": "79bfa6cf2180ac0771e6919cb57bee7931e0af10",
          "url": "https://github.com/epheo/portail/commit/959c7475b4e8dcfd098f1c8a5ef4afc073828180"
        },
        "date": 1795828761932,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 607,
            "range": "± 39",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 136,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 131,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 55,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 86,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 359972,
            "range": "± 15655",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 88,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 112,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 112,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 122,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 168,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 177,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 183,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 291,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 396,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 416,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 58,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 122,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 350,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 57,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 122,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 352,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 13,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 81,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 162,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 228,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 367,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 640,
            "range": "± 41",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 63,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 64,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 63,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 64,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 64,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 64,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 63,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 54,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 67,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 87,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 68,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 67,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 15,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 87,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 83,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 83,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 56,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 57,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 58,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 54,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 69,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 43,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 64,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 99,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 124,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 8,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 144,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 49,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 485,
            "range": "± 100",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 91,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 61,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 40,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 68,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1091040,
            "range": "± 62544",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f0e7e6f7134d66cedcbfd669486dfae8cf20685b",
          "message": "Logging: debug! reads its arguments in release builds too, never running them (#67)\n\nA release build warned that a value used only by a debug line was unused: in release builds logging::debug! expanded to () and dropped its arguments.\n\nThe release macro now expands to a constant-false block that reads them, so they count as used and nothing runs or is emitted. Debug builds still re-export tracing::debug.\n\nChecked on all four gated bench suites against main: 72 benches, 67 identical to the instruction, none over the gate.\n\nAssisted by LLM",
          "timestamp": "2026-11-28T02:07:41+01:00",
          "tree_id": "b6483d0af30811de6a6c1f3b7fa3196b200abf22",
          "url": "https://github.com/epheo/portail/commit/f0e7e6f7134d66cedcbfd669486dfae8cf20685b"
        },
        "date": 1795829882316,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 630,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 135,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 130,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 56,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 86,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 376712,
            "range": "± 15860",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 88,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 113,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 111,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 120,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 167,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 177,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 182,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 298,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 405,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 421,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 58,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 122,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 352,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 57,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 122,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 353,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 13,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 81,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 163,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 230,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 369,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 642,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 63,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 64,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 63,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 64,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 65,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 64,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 63,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 54,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 67,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 86,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 68,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 67,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 88,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 83,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 83,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 56,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 57,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 58,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 54,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 69,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 37,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 64,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 99,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 124,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 8,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 142,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 50,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 454,
            "range": "± 98",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 87,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 62,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 40,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 69,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1060903,
            "range": "± 52777",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d67c3a166efdabbf1d6ccafdfa8a8459e3fdfb36",
          "message": "Bench: a port already taken fails the run, where it measured whoever held it (#68)\n\nThe proxy bench took a port for ready as soon as anything listened on it, and its child's output goes nowhere. With a process left on the proxy's port by another run, the proxy it spawned failed to bind, unseen, and the load went to the stale one.\n\n- A port must be free before its process is spawned.\n- The process must still be there when its port answers.\n- A measured process that left during the run fails the read of its CPU time, where a zombie's read as zero.\n\nAssisted by LLM",
          "timestamp": "2026-11-28T02:37:18+01:00",
          "tree_id": "aea35e794b527bd364fcd8e40f7f6993a95f19b5",
          "url": "https://github.com/epheo/portail/commit/d67c3a166efdabbf1d6ccafdfa8a8459e3fdfb36"
        },
        "date": 1795831480288,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 472,
            "range": "± 45",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 106,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 105,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 39,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 66,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 272029,
            "range": "± 14516",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 69,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 90,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 88,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 88,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 123,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 130,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 134,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 202,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 266,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 280,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 45,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 100,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 290,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 45,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 100,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 289,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 9,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 64,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 124,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 184,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 326,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 586,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 50,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 51,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 50,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 51,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 51,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 51,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 49,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 43,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 54,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 69,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 54,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 54,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 72,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 65,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 65,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 41,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 42,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 40,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 52,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 51,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 78,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 90,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 122,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 40,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 359,
            "range": "± 67",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 70,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 49,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 57,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 916958,
            "range": "± 28225",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 14,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2cb47a7ea625d7411ac621f8060a6d8201491258",
          "message": "Managed Gateways: GatewayParameters accessLog and http2 (#66)\n\nRoadmap step 6, part 1: Managed Gateways can turn on the access log and HTTP/2, which only Unmanaged data planes could until now.\n\n- GatewayParameters accessLog: Disabled | Stdout. Stdout passes --access-log=-: one JSON line per HTTP response on the data plane's stdout.\n- GatewayParameters http2: Disabled | Enabled. Enabled passes --http2: TLS-terminate listeners offer h2 by ALPN, each stream bridged through the HTTP/1.1 engine.\n- Both default Disabled. The class's parameters or the Gateway's set them; the cost falls on that Gateway's pods. Either field rolls the Deployment, and sets nothing on an Unmanaged Gateway.\n\nA bench scenario comes with it: the no-filter path with the access log on costs 4.8us of proxy CPU per request against 3.2us, which a following change cuts.\n\nAssisted by LLM",
          "timestamp": "2026-11-28T02:37:14+01:00",
          "tree_id": "1257ef06b92e5a9051eb1e058200cf6fa36a9702",
          "url": "https://github.com/epheo/portail/commit/2cb47a7ea625d7411ac621f8060a6d8201491258"
        },
        "date": 1795831499767,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 425,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 96,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 92,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 41,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 69,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 239988,
            "range": "± 6455",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 61,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 78,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 76,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 78,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 114,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 119,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 125,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 196,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 253,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 25,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 266,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 42,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 96,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 302,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 42,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 96,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 302,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 63,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 136,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 212,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 342,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 618,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 50,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 50,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 49,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 46,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 50,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 50,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 47,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 40,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 51,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 73,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 52,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 53,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 8,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 66,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 5,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 67,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 67,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 29,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 31,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 32,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 44,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 26,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 21,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 70,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 88,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 9,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 141,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 400,
            "range": "± 59",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 57,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 22,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1027713,
            "range": "± 37598",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 0,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 9,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 0,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "65dd9b6bd86079c876c673e9f0c728eb2dc26381",
          "message": "Managed Gateways: Service externalIPs within the GatewayClass's allowlist, one address one Gateway (#71)\n\nRoadmap step 6, part 2: a Managed Gateway's IPAddress can become its Service's externalIP, within an allowlist the cluster administrator owns.\n\n- Default off: no allowlist, no externalIP on any Service.\n- Only the GatewayClass's parameters set service.externalIPs.allowedCIDRs. On a Gateway's own parameters it is refused (Accepted=False InvalidParameters), and a malformed entry fails the class.\n- An IPAddress inside the list goes on the Gateway's Service. Outside it, or with no list: Programmed=False AddressNotUsable.\n- One address, one Gateway: the oldest asker holds it (creationTimestamp, then namespace and name); the others are AddressNotUsable, naming the holder only within their own namespace.\n- An IPv4 address written as IPv4-mapped IPv6 is refused, so it cannot take an address another Gateway holds.\n- Claims wake the other Gateways asking for an address that changed hands.\n\nBehaviour change: a Managed Gateway with a Service and an IPAddress it does not hold reports AddressNotUsable where it reported AddressNotAssigned.\n\nAssisted by LLM",
          "timestamp": "2026-11-28T03:22:49+01:00",
          "tree_id": "9d46b5319ed75e058e937cf44afc80c176ca3365",
          "url": "https://github.com/epheo/portail/commit/65dd9b6bd86079c876c673e9f0c728eb2dc26381"
        },
        "date": 1795834400188,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 607,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 136,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 131,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 54,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 87,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 364794,
            "range": "± 14617",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 88,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 112,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 111,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 122,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 167,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 182,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 182,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 294,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 387,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 399,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 57,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 122,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 350,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 57,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 122,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 350,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 13,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 81,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 162,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 230,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 365,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 642,
            "range": "± 38",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 63,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 64,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 63,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 65,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 65,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 64,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 63,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 54,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 67,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 86,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 68,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 68,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 92,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 83,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 83,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 55,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 57,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 58,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 54,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 69,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 37,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 63,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 99,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 50,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 124,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 8,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 143,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 49,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 502,
            "range": "± 105",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 88,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 63,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 39,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 66,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1098803,
            "range": "± 75733",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "491de12420b49dbdddd79a11ba4764ae147b2f1b",
          "message": "Data plane: access log lines batch per worker thread, handed over as it parks or past 16 KiB (#70)\n\nThe access log's cost per request, from +1.59us to +0.75us, with no timer and nothing new on the path when it is off.\n\n- A line is formatted straight into its thread's pending buffer: no String of its own, no channel operation.\n- The buffer goes to the writer when the worker parks or once it holds 16 KiB: an idle worker's lines go at once, a busy one's by size, none on a clock.\n- The queue towards the writer is bounded by bytes, 2 MiB; past it a buffer is dropped whole and its lines counted.\n- The park hook is registered only with --access-log.\n- At shutdown, finish hands every thread's buffer over itself and waits for the writer's flush: the last lines are written, and no worker is waited on.\n- Lines keep their order per thread only; each carries its timestamp.\n\nAssisted by LLM",
          "timestamp": "2026-11-28T03:48:07+01:00",
          "tree_id": "f162062ff078b963e0177c9940a557d02f725d4b",
          "url": "https://github.com/epheo/portail/commit/491de12420b49dbdddd79a11ba4764ae147b2f1b"
        },
        "date": 1795835890481,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 608,
            "range": "± 27",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 135,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 131,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 55,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 86,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 381987,
            "range": "± 19486",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 88,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 111,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 111,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 120,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 167,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 180,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 183,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 292,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 397,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 411,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 57,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 122,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 350,
            "range": "± 32",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 57,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 122,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 349,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 13,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 81,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 161,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 230,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 368,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 642,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 63,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 64,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 63,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 64,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 65,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 64,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 63,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 54,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 67,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 86,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 68,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 67,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 90,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 83,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 83,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 56,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 57,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 58,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 54,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 69,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 43,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 37,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 64,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 99,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 124,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 8,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 130,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 49,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 435,
            "range": "± 77",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 87,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 62,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 40,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 69,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1071262,
            "range": "± 51689",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "255b00f5bd74e48e6a9f23841a79c73a6179c5d1",
          "message": "Data plane: a connection's task is its own kind's size, and a TCP-only port goes straight to the relay (#72)\n\nThe accept loop spawned one future for every kind of connection. A task is allocated at the size of everything it might do, so each connection carried the TLS path and the HTTP engine: 18.6 KiB, for a TCP tunnel as for anything else.\n\n- The loop spawns a task per kind: a TLS port's, a TCP-only port's, an HTTP port's.\n- A port with TCP routes and no HTTP route is routed by the listener and handed to the relay (relay::handle_tcp_route), with no HTTP connection state and no pool. The engine no longer has that branch: its state tells it whether a TCP route may take what it sniffs, from the same look at the table.\n- After a sniff, the engine lets go of its state and its read buffer before the relay starts.\n\nPer idle connection, fresh process: a TCP tunnel 25.4 KiB to 19.6 KiB, a plain HTTP keep-alive connection 20.5 KiB to 16.3 KiB. Proxy bench level on six scenarios, the TCP echo 3% cheaper.\n\nAssisted by LLM",
          "timestamp": "2026-11-28T03:48:04+01:00",
          "tree_id": "a8fec99c98acd1ffc2d5ec84300eebd96c842d72",
          "url": "https://github.com/epheo/portail/commit/255b00f5bd74e48e6a9f23841a79c73a6179c5d1"
        },
        "date": 1795836171062,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 584,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 138,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 128,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 62,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 98,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 340531,
            "range": "± 11142",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 86,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 111,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 108,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 115,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 164,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 162,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 162,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 264,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 336,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 353,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 61,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 128,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 392,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 62,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 127,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 392,
            "range": "± 25",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 13,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 91,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 155,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 242,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 452,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 809,
            "range": "± 28",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 70,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 71,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 68,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 68,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 69,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 70,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 68,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 61,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 73,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 91,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 77,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 77,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 90,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 88,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 88,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 42,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 45,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 58,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 39,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 32,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 53,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 95,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 131,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 19,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 208,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 647,
            "range": "± 126",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 61,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 61,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 33,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 60,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1634984,
            "range": "± 39185",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 12,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "04615b1eac1b089f4467a5fdd59e0c04bc2ec21c",
          "message": "Data plane: no binding _-prefixed for the release debug! any more (#69)\n\nThe release debug! macro reads its arguments since #67, so a binding used only by a debug line is no longer unused there.\n\nEvery binding that carried a _ prefix for that reason loses it, across the data plane and config, with the two comments that explained it.\n\nAssisted by LLM",
          "timestamp": "2026-11-28T03:55:29+01:00",
          "tree_id": "5213099e72c84766c4fc6567b66c3385a00cf340",
          "url": "https://github.com/epheo/portail/commit/04615b1eac1b089f4467a5fdd59e0c04bc2ec21c"
        },
        "date": 1795836176391,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 480,
            "range": "± 37",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 107,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 101,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 39,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 65,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 272988,
            "range": "± 9819",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 69,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 90,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 88,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 88,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 123,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 130,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 135,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 204,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 270,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 290,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 45,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 100,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 290,
            "range": "± 28",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 45,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 100,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 289,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 9,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 64,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 124,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 184,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 326,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 586,
            "range": "± 26",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 50,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 51,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 50,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 51,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 51,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 51,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 50,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 43,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 54,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 69,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 54,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 54,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 13,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 73,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 66,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 66,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 43,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 43,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 40,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 51,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 54,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 79,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 91,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 112,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 41,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 376,
            "range": "± 70",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 68,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 47,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 51,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 969241,
            "range": "± 107318",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 14,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5465d08225ef4de8ee6699bf0cbe4c361e280fdd",
          "message": "Data plane: a ClientHello's second segment is waited for, not slept on, and its peek buffer leaves the task (#73)\n\nThe peek at a TLS connection's ClientHello slept 1 ms and looked again when the hello was not whole, and its 16 KiB window was part of the connection's task for as long as the connection lived.\n\n- The rest of a hello is waited for: the peek runs inside try_io and refuses a look that shows nothing new as WouldBlock, so the runtime waits for the socket's next event. No sleep, no poll.\n- A close ends it at once: the loop asks is_read_closed before it waits again.\n- The window is a buffer of its own, 2 KiB grown to 16 KiB when a record needs it, uninitialized, gone when the peek returns.\n- The h2 bridge and the HTTP/1 engine are boxed behind the handshake: a TLS port's task goes from 18,568 to 3,504 bytes.\n\nMeasured: a ClientHello in two segments starts its handshake 77us after its last byte, where it took 1,136us. An idle terminated TLS connection costs 27.4 KiB of resident memory, from 37.5; an idle passthrough tunnel 21.3, from 36.4.\n\nBehaviour change: a TLS connection whose ClientHello stops short and then closes is dropped when it closes, where it was held until clientHeaderTimeout.\n\nAssisted by LLM",
          "timestamp": "2026-11-28T04:17:29+01:00",
          "tree_id": "721c5114222e38798ec8acb68af61c6a6e006902",
          "url": "https://github.com/epheo/portail/commit/5465d08225ef4de8ee6699bf0cbe4c361e280fdd"
        },
        "date": 1795837678625,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 606,
            "range": "± 25",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 135,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 130,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 55,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 87,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 363088,
            "range": "± 17092",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 88,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 111,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 111,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 119,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 167,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 178,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 183,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 293,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 408,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 394,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 57,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 122,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 350,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 57,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 122,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 350,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 13,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 82,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 163,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 229,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 369,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 644,
            "range": "± 26",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 63,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 64,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 63,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 66,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 65,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 64,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 63,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 54,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 67,
            "range": "± 158",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 86,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 68,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 67,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 90,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 83,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 83,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 56,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 57,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 58,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 54,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 70,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 37,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 63,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 99,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 124,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 8,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 140,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 50,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 466,
            "range": "± 72",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 90,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 62,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 40,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 68,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1051022,
            "range": "± 24874",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "80f732af1755812518ab64b65c795ce6772c06c3",
          "message": "Docs: what an idle connection costs, next to the Managed pod's memory limit (#75)\n\nRoadmap step 6, last part: one line in docs/deployment.md beside the resources default.\n\n- 3 to 5 KiB per idle TCPRoute or TLS passthrough tunnel.\n- About 16 KiB per idle HTTP/1.1 connection or upgraded one; 27 KiB over terminated TLS.\n- So the 256Mi limit holds some ten thousand idle HTTP connections, or several tens of thousands of tunnels.\n\nMeasured on a fresh process with #72, #73 and #74.\n\nAssisted by LLM",
          "timestamp": "2026-11-28T04:50:29+01:00",
          "tree_id": "918385adb44b3f27034e46b279fdb3b7e43442f4",
          "url": "https://github.com/epheo/portail/commit/80f732af1755812518ab64b65c795ce6772c06c3"
        },
        "date": 1795839490846,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 623,
            "range": "± 35",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 106,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 101,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 39,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 65,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 272190,
            "range": "± 3961",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 69,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 90,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 88,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 88,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 123,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 130,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 134,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 200,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 262,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 282,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 45,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 99,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 289,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 45,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 99,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 289,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 10,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 64,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 124,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 184,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 326,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 586,
            "range": "± 25",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 50,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 51,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 50,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 51,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 51,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 51,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 50,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 43,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 54,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 69,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 54,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 54,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 72,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 65,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 65,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 41,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 43,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 40,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 52,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 51,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 78,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 101,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 6,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 113,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 399,
            "range": "± 128",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 68,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 48,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 51,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 961877,
            "range": "± 21111",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 14,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "7404ffe63226d5e773991717d1cf1343c34648b7",
          "message": "Data plane: a relay borrows its buffer for a read; an idle tunnel holds none (#74)\n\nEach direction of a relay kept its read buffer for as long as the tunnel lived: two of 8 KiB, zeroed and so resident, 16 of the 19.6 KiB an idle TCP tunnel cost. A buffer grown by a burst was given back by a timer, after a second without bytes.\n\n- A direction borrows its buffer for a read and gives it back once the bytes are written, or at once when the read finds none. A tunnel with nothing to move holds no buffer.\n- Buffers come from a few spares per worker thread and per size, so a busy relay allocates nothing per read.\n- The read size doubles while reads come back full, up to 64 KiB, and returns to 8 KiB after a short one. RELAY_BUF_IDLE and its timer are gone.\n\nMeasured: an idle TCP route tunnel costs 2.8 KiB of resident memory, from 19.6; an idle TLS passthrough tunnel 4.6, from 21.3. The relay bench is level and an echo costs 0.02us more per message. 32 paced tunnels on one worker make 0 to 27 allocations per GiB, where the relay before the series made 1,407 to 2,271.\n\nAssisted by LLM",
          "timestamp": "2026-11-28T04:50:26+01:00",
          "tree_id": "c3830e3381f65885fa1fa14043b33d66cb3dc423",
          "url": "https://github.com/epheo/portail/commit/7404ffe63226d5e773991717d1cf1343c34648b7"
        },
        "date": 1795839656979,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 606,
            "range": "± 35",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 135,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 131,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 54,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 86,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 349968,
            "range": "± 15612",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 88,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 112,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 111,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 121,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 167,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 177,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 183,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 298,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 396,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 431,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 57,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 122,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 349,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 57,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 122,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 349,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 13,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 81,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 160,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 229,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 368,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 643,
            "range": "± 39",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 63,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 64,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 63,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 63,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 65,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 64,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 63,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 54,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 67,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 86,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 68,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 67,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 90,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 83,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 83,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 56,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 57,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 58,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 54,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 70,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 44,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 36,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 65,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 99,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 124,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 8,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 148,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 49,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 448,
            "range": "± 56",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 88,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 62,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 39,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 68,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1036742,
            "range": "± 55944",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "da9f0b2b264625ea53f2c939a4f420120d0b9dde",
          "message": "Data plane: a backend's TLS can be verified, under the policy its backendRef carries (#76)\n\nRoadmap step 7, the data-plane half. A backend on an https port was reached over TLS with no check of its certificate, and nothing could ask for one.\n\n- BackendRef.tls says what to check: the hostname sent and expected, or a list of subject alternative names one of which the certificate must carry, and what it chains to: the host's roots or a bundle of the config's backendCas. Both ride the config a snapshot already carries; an older data plane refuses them and serves on what it had. No PROTOCOL bump.\n- One connector per policy for the process, found again by what the policy says and by its bundle's SHA-256: it keeps the TLS sessions across route-table rebuilds, and an edited bundle shares nothing with the old one.\n- The pool keeps an idle TLS connection by (verified, name): a verified connection serves its own policy only.\n- A mirror is sent the way its backend is spoken to. One to an https port went out in the clear; it now goes over TLS.\n- What cannot be honoured fails closed: a missing or empty bundle, no system root, tls on a ref of a TCP, UDP or TLS route, on a Gateway, or on a port that takes a PROXY header reject that ref's share, and a config file is refused at load. A backend that fails the check gets no byte of the request and the client a 502.\n\nMeasured: verifying costs 66us of proxy CPU on a full handshake and nothing on a resumed session or a pooled connection. The request path is within one percent on five bench scenarios; 72 micro benches, none over the gate.\n\nAssisted by LLM",
          "timestamp": "2026-11-28T05:52:30+01:00",
          "tree_id": "f36f89d2b9c73ee52104abe9f6a1e952bf3a1875",
          "url": "https://github.com/epheo/portail/commit/da9f0b2b264625ea53f2c939a4f420120d0b9dde"
        },
        "date": 1795843216649,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 585,
            "range": "± 28",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 114,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 102,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 40,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 65,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 286509,
            "range": "± 9568",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 74,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 93,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 91,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 89,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 129,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 131,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 135,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 210,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 275,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 293,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 44,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 99,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 283,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 44,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 99,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 283,
            "range": "± 26",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 69,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 123,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 195,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 354,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 648,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 48,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 49,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 48,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 47,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 49,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 48,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 48,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 42,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 50,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 62,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 54,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 54,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 77,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 65,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 65,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 41,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 44,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 41,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 56,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 37,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 51,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 78,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 46,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 94,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 102,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 477,
            "range": "± 153",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 68,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 48,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 51,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 994297,
            "range": "± 23379",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 14,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b4f47b6204f19c574fc1f1e3e62f97a13ce52d87",
          "message": "Tests: binds_target_port_not_published names no port (#77)\n\nThe test bound target port 31080 and asked that published port 21080 be free: any process on the host holding either failed it.\n\n- The published port is one the test holds throughout, so a data plane that bound it would fail.\n- The target is found by the data plane's own bind over test_ports::candidates(), with no probe socket before it: one closed just before the bind can still be referenced by a test running beside this one.\n\nAssisted by LLM",
          "timestamp": "2026-11-28T05:57:39+01:00",
          "tree_id": "430d3addc9aeb8321bbcb345d47d0f1c5f1d057f",
          "url": "https://github.com/epheo/portail/commit/b4f47b6204f19c574fc1f1e3e62f97a13ce52d87"
        },
        "date": 1795843524196,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 579,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 114,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 102,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 40,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 64,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 286450,
            "range": "± 10282",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 73,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 92,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 91,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 89,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 125,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 132,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 135,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 204,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 268,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 288,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 44,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 99,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 284,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 44,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 99,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 284,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 63,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 122,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 195,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 354,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 648,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 48,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 49,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 48,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 48,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 49,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 49,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 48,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 42,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 50,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 61,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 54,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 54,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 13,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 76,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 64,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 65,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 41,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 42,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 45,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 55,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 30,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 51,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 78,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 92,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 115,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 378,
            "range": "± 85",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 68,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 48,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 51,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 943867,
            "range": "± 17246",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 14,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "f80a362538e82860fc4621d6a3f8b4e4aed07a60",
          "message": "Controller: BackendTLSPolicy watched, judged per Service port, reported and sent to the data plane (#78)\n\nRoadmap step 7, the controller half; the data plane's is #76.\n\n- A policy names a Service, or one of its ports by sectionName, in its own namespace. A port's own policy beats the Service's; of the policies naming one Service and section the oldest holds it, the others are Accepted=False Conflicted.\n- It applies to HTTP rule backendRefs and their request mirrors, the connections the data plane speaks TLS on.\n- caCertificateRefs are ConfigMaps with a ca.crt of usable trust anchors; wellKnownCACertificates System is the data plane host's store. ConfigMaps are watched by metadata only, and a pass GETs the ones its policies name, once per resourceVersion.\n- Whatever makes a holding policy unusable refuses the backend, never connects unverified: no valid CA, an unknown well-known set, a wildcard SAN hostname, a port that asks for a PROXY header. Its refs are invalid and their share answers 500.\n- A verified backend's refs carry tls, and the config's backendCas each bundle once, named by its SHA-256.\n- Status: one ancestor per Gateway routing to the Service, with Accepted and ResolvedRefs.\n- Features claimed: BackendTLSPolicy, BackendTLSPolicySANValidation.\n\nThe controller's ClusterRole gains backendtlspolicies get, list, watch and status patch, and configmaps get, list, watch cluster-wide.\n\nData planes upgrade before the controller: an older one refuses a configuration carrying tls or backendCas and keeps serving its last.\n\nAssisted by LLM",
          "timestamp": "2026-11-28T06:29:06+01:00",
          "tree_id": "210d4b3dbc5d0cc37e79f0cadc33f0de11e3e965",
          "url": "https://github.com/epheo/portail/commit/f80a362538e82860fc4621d6a3f8b4e4aed07a60"
        },
        "date": 1795845429708,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 426,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 104,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 91,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 41,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 70,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 237898,
            "range": "± 5114",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 68,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 86,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 84,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 84,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 114,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 115,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 119,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 187,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 247,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 26,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 13,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 255,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 40,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 93,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 289,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 40,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 93,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 289,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 61,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 146,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 215,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 344,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 623,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 47,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 48,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 46,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 45,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 49,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 48,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 45,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 38,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 47,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 57,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 50,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 47,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 8,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 72,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 5,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 64,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 64,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 29,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 30,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 34,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 45,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 29,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 25,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 40,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 68,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 91,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 9,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 148,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 375,
            "range": "± 49",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 47,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 25,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 44,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1004357,
            "range": "± 20691",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 0,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 9,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 0,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "5bef726e828e9c62b987350f893dd6608a590487",
          "message": "Data plane: the recovery probe reaches a backend as its requests do (#79)\n\nAn ejected backend was probed with a TCP connect. One that accepts and then fails its TLS handshake, or its BackendTLSPolicy, was brought back by it, took its share again and failed it until the next ejection.\n\n- The probe speaks the backend's protocol: the handshake over TLS, the certificate checked under a policy. It goes through proto.over, as requests and mirrors do.\n- A backend holds one BackendProto in place of a TLS flag and an optional policy, which could disagree.\n\nBehaviour change: an ejected backend on an https port comes back when a TLS handshake with it succeeds, where an accepted connect was enough. Plain backends and L4 routes are probed as before.\n\n71 gated micro benches, none over; a backend record is 112 bytes, from 96.\n\nAssisted by LLM",
          "timestamp": "2026-11-28T06:36:07+01:00",
          "tree_id": "07391a9ce4e168fbfc08eb80806160ba94115458",
          "url": "https://github.com/epheo/portail/commit/5bef726e828e9c62b987350f893dd6608a590487"
        },
        "date": 1795846244816,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 586,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 129,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 125,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 59,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 90,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 331567,
            "range": "± 12314",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 86,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 107,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 107,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 116,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 166,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 161,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 159,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 259,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 315,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 331,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 55,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 122,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 377,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 55,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 123,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 379,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 12,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 82,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 158,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 251,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 465,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 843,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 64,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 66,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 64,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 64,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 66,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 66,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 64,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 54,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 64,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 78,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 67,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 66,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 14,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 93,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 83,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 82,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 40,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 42,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 44,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 54,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 61,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 40,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 34,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 56,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 94,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 40,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 126,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 19,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 209,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 790,
            "range": "± 156",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 59,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 56,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 36,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 60,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1768061,
            "range": "± 197326",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "03219113a77f3aadf4105e8aec242db57c12b0c2",
          "message": "Controller: a read that may pass next time writes no status, and comes back with a backoff (#80)\n\nA CA ConfigMap GET answering 5xx, or a NetworkAttachmentDefinition never read before not read, rejected the pass, and a rejected pass wrote Programmed=False until the retry 30 s later. One apiserver 503 or 429 flapped the condition of a Gateway that went on serving.\n\n- A third outcome beside a plan and a rejection: Retry. Nothing is written, published or provisioned, and the pass comes back.\n- Which failures: an API 429 or 5xx, or no answer. A 401, 403 or 422 stays Rejected and status says why; a 404 is what it was.\n- When it comes back: kube's watcher backoff per Gateway, 0.8 s doubled to 30 s, jittered, started over after two quiet minutes. Not the fixed 30 s of error_policy.\n- portail_reconcile_retries_total counts the passes that came back so.\n\nAssisted by LLM",
          "timestamp": "2026-11-28T07:19:32+01:00",
          "tree_id": "e4859fba0d9582e2a77e70f968334fae059554d5",
          "url": "https://github.com/epheo/portail/commit/03219113a77f3aadf4105e8aec242db57c12b0c2"
        },
        "date": 1795848862346,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 628,
            "range": "± 31",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 140,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 133,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 54,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 85,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 340432,
            "range": "± 16785",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 82,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 113,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 114,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 119,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 176,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 178,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 177,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 278,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 364,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 30,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 14,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 379,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 58,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 133,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 397,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 58,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 133,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 397,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 85,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 167,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 266,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 474,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 881,
            "range": "± 47",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 64,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 64,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 63,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 65,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 65,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 64,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 62,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 54,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 65,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 81,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 69,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 67,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 9,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 15,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 92,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 88,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 87,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 48,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 53,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 54,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 51,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 63,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 38,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 32,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 59,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 96,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 118,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 18,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 195,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 792,
            "range": "± 178",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 78,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 60,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 36,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 62,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1840819,
            "range": "± 52796",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 15,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "19c6896c6ad31847ec62aa24e9aa5f947fc8a70e",
          "message": "The HTTPRoute CORS filter: preflights answered by the gateway, the allowed origin echoed on every answer (#81)\n\nRoadmap step 8, first half, controller and data plane together.\n\n- A rule's CORS filter says which origins its responses are shared with: exact, under a host starting with `*`, or all. An allowed origin is always echoed, never answered with `*`, so every response of the rule varies by Origin.\n- A preflight is answered 204 before a backend is chosen, with the configured methods and headers, or the requested ones where the config says `*`; 403 from an origin that is not allowed.\n- On a response the filter's headers stand in for the backend's own. The gateway's own answers on the rule, a redirect or an error, carry them too: a browser then reports that answer, not a CORS failure.\n- Nothing is echoed that was not parsed first; a configured value that cannot be a header rejects the route.\n- The controller converts the filter field for field and claims HTTPRouteCORS. An older data plane refuses a config carrying the filter and serves on what it had.\n\nMeasured: the request path is level on the proxy bench; the request analysis reads 13 to 21 instructions more. Conformance: HTTPRouteCORS passed in CI.\n\nAssisted by LLM",
          "timestamp": "2026-11-28T07:55:13+01:00",
          "tree_id": "cd9ea161e24051158398f0bb84e06e1ab32e8c64",
          "url": "https://github.com/epheo/portail/commit/19c6896c6ad31847ec62aa24e9aa5f947fc8a70e"
        },
        "date": 1795850789318,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 594,
            "range": "± 40",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 130,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 128,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 53,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 85,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 359502,
            "range": "± 15824",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 92,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 111,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 110,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 130,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 177,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 180,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 185,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 291,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 406,
            "range": "± 28",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 406,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 55,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 123,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 349,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 55,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 123,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 349,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 13,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 79,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 174,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 252,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 410,
            "range": "± 28",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 722,
            "range": "± 39",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 61,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 62,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 61,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 60,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 62,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 62,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 60,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 52,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 63,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 76,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 67,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 66,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 93,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 80,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 80,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 60,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 60,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 63,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 57,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 70,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 45,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 40,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 67,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 99,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 125,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 8,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 144,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 47,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 547,
            "range": "± 150",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 86,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 62,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 40,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 66,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1110130,
            "range": "± 43620",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "4bf11aed8c8cf255240f806eba9cea08493fdd7f",
          "message": "HTTPRoute retries: a request whole in hand attempted again after a refused connect, a listed status or a backend timeout (#82)\n\nRoadmap step 8, second half, controller and data plane together.\n\n- A request is attempted again when its backend refuses or resets the connection, or answers one of the rule's codes. A connect or an answer that takes the whole budget is tried again only when the rule sets timeouts.backendRequest, as the API asks.\n- Only a request whole in hand: its body arrived with its head. Nothing is buffered for a retry, and an upgrade is never retried.\n- Each attempt chooses its backend again; a refused share ends the attempts with its answer. timeouts.request bounds them all: none starts once it has no room, and the client gets its 504.\n- backoff, when set: the base doubled per attempt, at most ten times the base, jittered. None when unset.\n- A mirror is copied once and 100 Continue sent once, however many attempts.\n- attempts is one when not written, as the CRD defaults it, and at most 100: a rule above it is rejected.\n- The controller converts the stanza within the API's bounds and claims HTTPRouteRetryCodes and HTTPRouteRetryConnectionError. An older data plane refuses a config carrying it.\n\nMeasured: the request path reads 90 to 115 more instructions per request, under 1%, and makes the same system calls. An attempt function awaited in a loop cost 300 more, its 4 KiB future moved on every request: one function with one loop avoids it. Conformance: HTTPRouteRetry, -ConnectionError, -WithBackendTimeout and -WithRequestTimeout passed in CI.\n\nAssisted by LLM",
          "timestamp": "2026-11-28T09:19:26+01:00",
          "tree_id": "4d1568bb8d339f4d542ead8f73b09e5918bdfdfa",
          "url": "https://github.com/epheo/portail/commit/4bf11aed8c8cf255240f806eba9cea08493fdd7f"
        },
        "date": 1795855671091,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 480,
            "range": "± 33",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 105,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 100,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 38,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 66,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 273235,
            "range": "± 12559",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 69,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 90,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 90,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 88,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 124,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 126,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 130,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 201,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 281,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 34,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 289,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 44,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 99,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 285,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 44,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 99,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 283,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 63,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 122,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 195,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 354,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 648,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 48,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 48,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 48,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 49,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 49,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 48,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 47,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 42,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 50,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 61,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 53,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 54,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 13,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 76,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 65,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 65,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 43,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 41,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 52,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 50,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 78,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 96,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 113,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 368,
            "range": "± 90",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 67,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 48,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 30,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 57,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 966911,
            "range": "± 44626",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 14,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "c4ae49f3e6c2436e9d93282de5099fbde1327469",
          "message": "Conformance: kind v0.33.0, which lists its clusters on podman 6 (#84)\n\nkind 0.31.0 lists clusters with `{{index .Labels ...}}`, and podman 6 made `.Labels` a list: the harness failed before creating a cluster on a host with podman 6. kind 0.33.0 uses `{{.Label ...}}` on podman 5 and newer.\n\nkind's default node image moves from Kubernetes v1.35.0 to v1.37.0, for the CI's docker runs too. The whole v1.7.0 suite passes on it, locally with podman 6.2 and in CI.\n\nAssisted by LLM",
          "timestamp": "2026-11-28T10:20:58+01:00",
          "tree_id": "110daa5192c3d76afdd380d6e605aceb90359498",
          "url": "https://github.com/epheo/portail/commit/c4ae49f3e6c2436e9d93282de5099fbde1327469"
        },
        "date": 1795859149112,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 342,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 77,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 71,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 25,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 44,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 187818,
            "range": "± 16871",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 48,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 62,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 63,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 60,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 86,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 92,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 98,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 143,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 210,
            "range": "± 16",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 24,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 211,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 27,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 65,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 192,
            "range": "± 27",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 28,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 65,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 193,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 6,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 41,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 78,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 136,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 261,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 461,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 30,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 31,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 30,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 31,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 30,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 30,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 31,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 26,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 31,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 37,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 32,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 32,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 6,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 9,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 43,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 7,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 42,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 41,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 25,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 26,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 26,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 20,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 58,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 32,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 67,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 130,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 25,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 316,
            "range": "± 44",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 40,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 19,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 33,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 841942,
            "range": "± 167729",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 7,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 0,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "2be6120b4c701f412d940c5b07ae03bc71a63de7",
          "message": "Controller: HTTPRoute read with the experimental channel's types; what the proxy does not do is refused (#85)\n\nThe controller read HTTPRoute with gateway_api's standard types, while the clusters run the experimental CRDs. A route with an ExternalAuth filter failed its decode: never seen when created, and when a served route was edited to add one, its old version went on being served. sessionPersistence was dropped on decode and the route served without it.\n\nHTTPRoute is now read with the experimental types, a superset, as TCP, TLS and UDP routes already are. ExternalAuth and sessionPersistence are refused, Accepted=False UnsupportedValue. useDefaultGateways stays without effect: no Gateway of portail's is a default one.\n\nAssisted by LLM",
          "timestamp": "2026-11-28T11:37:36+01:00",
          "tree_id": "0e95bda1e9b513cfbf2210169aa399c1587c7fc0",
          "url": "https://github.com/epheo/portail/commit/2be6120b4c701f412d940c5b07ae03bc71a63de7"
        },
        "date": 1795863734578,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 329,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 73,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 78,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 25,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 44,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 181756,
            "range": "± 14693",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 48,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 61,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 61,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 61,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 80,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 84,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 87,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 137,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 208,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 23,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 9,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 208,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 27,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 63,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 192,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 27,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 63,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 198,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 40,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 76,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 128,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 250,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 446,
            "range": "± 47",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 30,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 30,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 29,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 30,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 30,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 31,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 29,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 25,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 31,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 37,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 32,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 31,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 9,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 43,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 7,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 40,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 39,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 25,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 26,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 27,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 26,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 37,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 20,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 31,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 58,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 66,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 134,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 20,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 316,
            "range": "± 43",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 32,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 18,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 835784,
            "range": "± 55630",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 7,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 0,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "e597ec02f0c90e616326e57b94b69dc92d0c4b70",
          "message": "Data plane: a keep-alive connection waiting for its next request holds no buffer (#83)\n\nWhile a connection waits for its next request, its read buffer, response-head buffer and outgoing-head scratch are its worker thread's, for whichever of the thread's connections next has bytes. The wait borrows them only while a read finds bytes; a closing connection gives them to the thread too. At most 16 sets per thread, each buffer within its kind's most.\n\nProxy memory per idle connection: 16,777 to 7,433 bytes for HTTP/1.1 keep-alive, 27,646 to 18,319 over terminated TLS. A churned connection allocates 10 times, from 13; an h2 request through the bridge 17, from 20.\n\nThe cost, the user's choice to take: about 190 instructions per keep-alive request whose next one is not already waiting (+1.2% to +1.6%). Pinned CPU per request +0 to +1.9%. Peak RSS under load +1 to 2 MiB, the threads' spares.\n\nAssisted by LLM",
          "timestamp": "2026-11-28T12:15:47+01:00",
          "tree_id": "2a210433989bd1ab5ae732bbc9da2bd7af83157d",
          "url": "https://github.com/epheo/portail/commit/e597ec02f0c90e616326e57b94b69dc92d0c4b70"
        },
        "date": 1795866415944,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 621,
            "range": "± 34",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 142,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 129,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 53,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 87,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 344440,
            "range": "± 20347",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 87,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 120,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 108,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 123,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 169,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 171,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 183,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 298,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 405,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 416,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 55,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 121,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 349,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 55,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 120,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 349,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 13,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 79,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 174,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 252,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 410,
            "range": "± 24",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 722,
            "range": "± 34",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 61,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 62,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 61,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 60,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 62,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 62,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 60,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 52,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 63,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 75,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 67,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 67,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 93,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 81,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 80,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 54,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 56,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 58,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 53,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 66,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 43,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 66,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 102,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 128,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 8,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 140,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 61,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 467,
            "range": "± 69",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 85,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 62,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 40,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 67,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1144028,
            "range": "± 31681",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "b30782d9902d06d9e24562ba70ed8a98df8138e1",
          "message": "gRPC calls in the access log and the request-duration histogram (#87)\n\nA gRPC call has its access log line, with grpc_status, the code it ended with: its backend's, from its trailers or its trailers-only head, or the proxy's own when it answered itself (backend null). The line is written however the call ends, as a cancelled call is gRPC's routine end: one ended before its answer's head has status 0 and no grpc_status.\n\nA proxied call is observed in portail_request_duration_seconds as its answer's head leaves: a streaming call may last hours and would own the sum, as an upgrade tunnel would, and the proxy cannot tell one from a unary call.\n\nCost: about +2% user CPU per call (0.08 us unary), mostly the two clock reads, as HTTP pays.\n\nAssisted by LLM",
          "timestamp": "2026-11-29T12:15:13+01:00",
          "tree_id": "23f5e43f929993cd2c4941f185382ce95f3370a2",
          "url": "https://github.com/epheo/portail/commit/b30782d9902d06d9e24562ba70ed8a98df8138e1"
        },
        "date": 1795952818121,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 613,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 142,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 135,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 56,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 88,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 383869,
            "range": "± 18161",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 95,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 116,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 118,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 125,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 167,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 182,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 189,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 319,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 368,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 394,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 56,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 120,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 349,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 56,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 120,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 360,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 13,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 79,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 173,
            "range": "± 30",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 251,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 410,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 722,
            "range": "± 30",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 61,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 62,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 61,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 61,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 62,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 62,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 60,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 52,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 63,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 76,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 67,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 67,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 93,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 80,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 81,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 54,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 56,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 58,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 53,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 69,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 37,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 66,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 102,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 123,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 8,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 185,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 46,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 441,
            "range": "± 54",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 97,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 61,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 40,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 66,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1126243,
            "range": "± 27218",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "d6f2f57f00525a427ba865364b8e4db408161da9",
          "message": "ListenerSet: a Gateway serves the listeners of the sets it admits (#88)\n\nRoadmap step 10, controller only: a set's listeners reach the data plane as listeners.\n\nA Gateway admits ListenerSets by allowedListeners, none by default, and serves their listeners with its own: the Gateway's first, then the sets by creationTimestamp, then namespace/name. Conflicts resolve object by object: a listener losing to an earlier object's takes none of its siblings with it; two of one object both lose. A conflicted listener's Programmed reason is its conflict.\n\nA route reaches a set's listeners by a parentRef of kind ListenerSet, its status entry naming the set. A set's listener refers to its certificates as ListenerSet from the set's namespace, permission decided per listener.\n\nEach set gets Accepted and Programmed, with NotAllowed, ParentNotAccepted or ListenersNotValid, and its listeners' entries. The Gateway's own Accepted speaks of its own listeners, and attachedListenerSets counts the accepted sets. ListenerSet is claimed: the 13 v1.7.0 tests pass.\n\nAssisted by LLM",
          "timestamp": "2026-11-29T12:46:36+01:00",
          "tree_id": "8f6a0dbe93af1706d1000d3e4ebec984957b687f",
          "url": "https://github.com/epheo/portail/commit/d6f2f57f00525a427ba865364b8e4db408161da9"
        },
        "date": 1795954518181,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 480,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 108,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 103,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 40,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 64,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 282911,
            "range": "± 17440",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 72,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 92,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 90,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 89,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 124,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 127,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 132,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 203,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 258,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 271,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 44,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 99,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 283,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 44,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 99,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 283,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 63,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 122,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 195,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 354,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 649,
            "range": "± 28",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 48,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 48,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 48,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 49,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 49,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 48,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 48,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 42,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 50,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 62,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 53,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 54,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 76,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 65,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 65,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 43,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 44,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 40,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 52,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 31,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 50,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 78,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 91,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 146,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 37,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 379,
            "range": "± 86",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 69,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 48,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 30,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 51,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 952661,
            "range": "± 22803",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 14,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "53d82289a148bfaa0465cad29798161390884b7b",
          "message": "Data plane: a gRPC rule's refused filter names what it takes (#91)\n\nThe catch-all listed RequestMirror, which the arm above refuses.\nFound by portail-8c.\n\nAssisted by LLM",
          "timestamp": "2026-11-30T00:09:52+01:00",
          "tree_id": "e76cd65cc0e64d436f1ba32abfac7328873dfde9",
          "url": "https://github.com/epheo/portail/commit/53d82289a148bfaa0465cad29798161390884b7b"
        },
        "date": 1795995565970,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 481,
            "range": "± 30",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 112,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 103,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 40,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 72,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 286156,
            "range": "± 5017",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 73,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 93,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 91,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 90,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 124,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 127,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 131,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 216,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 261,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 34,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 15,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 272,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 44,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 99,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 284,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 44,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 99,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 284,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 63,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 122,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 195,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 354,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 649,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 49,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 48,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 49,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 49,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 50,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 48,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 48,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 41,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 50,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 61,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 53,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 54,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 75,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 10,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 65,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 65,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 41,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 43,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 44,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 40,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 52,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 35,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 31,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 52,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 93,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 36,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 91,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 6,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 146,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 488,
            "range": "± 113",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 68,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 48,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 30,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 51,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1004302,
            "range": "± 42988",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 14,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "513c20e2f20800b83554663bf166267ced7f9086",
          "message": "Tests: a log line the data plane writes is waited for (#92)\n\nIts output reaches the test through pipe readers, after the answer that caused it: a_backend_is_verified_as_the_snapshot_says read it once and failed in CI with the 502 already right.\nPortailProcess::wait_logged waits on a Condvar the pipe readers notify as they append: no poll. an_apiserver_refusal_is_a_configuration_error had a poll loop for the same and uses it now.\n\nAssisted by LLM",
          "timestamp": "2026-11-30T01:27:28+01:00",
          "tree_id": "08a21f9c98326738d4df5415e711fc736072a71b",
          "url": "https://github.com/epheo/portail/commit/513c20e2f20800b83554663bf166267ced7f9086"
        },
        "date": 1796000393632,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 609,
            "range": "± 19",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 142,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 137,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 56,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 86,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 382814,
            "range": "± 21488",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 97,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 116,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 118,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 125,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 167,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 182,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 188,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 312,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 369,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 34,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 391,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 56,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 126,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 352,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 56,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 125,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 351,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 13,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 79,
            "range": "± 12",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 174,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 252,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 410,
            "range": "± 77",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 722,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 62,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 62,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 62,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 60,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 62,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 62,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 60,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 52,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 63,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 75,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 67,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 67,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 94,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 80,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 81,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 54,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 56,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 58,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 53,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 70,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 44,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 37,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 65,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 100,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 122,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 8,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 185,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 46,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 440,
            "range": "± 56",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 86,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 61,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 40,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 66,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1151668,
            "range": "± 75181",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "49fdecf8134aded5bbc6db1a59bb586c362518d0",
          "message": "Release v0.4.0 (#89)\n\ndocs/upgrading.md: Gateway API CRDs v1.7.0 go first, which channel serves what, and the admission policy v1.7.0 installs. Downgrading: 0.3.0 needs the experimental channel, and an older controller ignores GRPCRoute and ListenerSet.\n\nAssisted by LLM",
          "timestamp": "2026-11-30T01:30:26+01:00",
          "tree_id": "0c54e7b181d66e0c8c78e4d3e1b096eb435ebe00",
          "url": "https://github.com/epheo/portail/commit/49fdecf8134aded5bbc6db1a59bb586c362518d0"
        },
        "date": 1796000567643,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 616,
            "range": "± 48",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 152,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 133,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 59,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 99,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 442083,
            "range": "± 24120",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 92,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 115,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 114,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 123,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 175,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 185,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 183,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 299,
            "range": "± 28",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 377,
            "range": "± 29",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 33,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 403,
            "range": "± 18",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 56,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 124,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 349,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 55,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 124,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 350,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 13,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 79,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 174,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 251,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 411,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 722,
            "range": "± 33",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 62,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 62,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 62,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 60,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 62,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 62,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 60,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 52,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 63,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 76,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 67,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 67,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 93,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 81,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 81,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 54,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 57,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 58,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 53,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 70,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 43,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 37,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 64,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 100,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 123,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 7,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 171,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 46,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 557,
            "range": "± 93",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 90,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 63,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 43,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 73,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1158709,
            "range": "± 43627",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 17,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "862f34bfbebaec22f8c2137e9e0e8fe4cc59a498",
          "message": "Lockfile: serde_json past three advisories; CI: advisories checked daily (#93)\n\nRUSTSEC-2026-0649, -0650 and -0659 hold cargo-deny, and with it every PR and release. serde, serde_core, serde_derive and pin-project-lite were yanked versions, updated too.\nci.yml runs only on a change of ours, so nothing told of them: advisories.yml checks daily.\n\nAssisted by LLM",
          "timestamp": "2026-12-25T10:47:23+01:00",
          "tree_id": "28c8e1748d1e30f0522280cf30bdaaf91ef00e14",
          "url": "https://github.com/epheo/portail/commit/862f34bfbebaec22f8c2137e9e0e8fe4cc59a498"
        },
        "date": 1798194209969,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 588,
            "range": "± 34",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 144,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 128,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 52,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 90,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 368108,
            "range": "± 19997",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 92,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 124,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 111,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 129,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 174,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 170,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 167,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 295,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 378,
            "range": "± 21",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 33,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 398,
            "range": "± 14",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 59,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 132,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 366,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 59,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 132,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 363,
            "range": "± 33",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 13,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 92,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 171,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 240,
            "range": "± 17",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 391,
            "range": "± 26",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 655,
            "range": "± 59",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 62,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 63,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 62,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 69,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 63,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 63,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 70,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 54,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 64,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 77,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 69,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 68,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 11,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 15,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 95,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 12,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 89,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 89,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 54,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 56,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 58,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 53,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 43,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 37,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 65,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 99,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 42,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 124,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 7,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 196,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 47,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 476,
            "range": "± 84",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 89,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 62,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 39,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 70,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1122858,
            "range": "± 75571",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 14,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      },
      {
        "commit": {
          "author": {
            "email": "root@epheo.eu",
            "name": "Thibaut Lapierre",
            "username": "epheo"
          },
          "committer": {
            "email": "noreply@github.com",
            "name": "GitHub",
            "username": "web-flow"
          },
          "distinct": true,
          "id": "ed10cdf4226dba8ab7e861a49ba8a9dd14d35dee",
          "message": "gRPC: cancelled calls end at the backend, forwarding claims dropped, rate limits applied (#94)\n\nA call cancelled while its backend was silent stayed open there: the proxy waited for the backend's next frame and never saw the client's reset. 250 such calls filled the backend connection's streams, and the client's next call hung. The wait for a frame now ends on the reset.\n\nA client's Forwarded, X-Forwarded-Host, -Port, -Proto, -Scheme and -Ssl reached the backend. They are dropped, as over HTTP/1. Header modifiers now apply after the proxy's own x-forwarded-* are added, as over HTTP/1: one setting x-forwarded-proto replaces it instead of adding a second.\n\nA RateLimitPolicy was reported programmed and never applied to gRPC calls. A client past its limit is answered RESOURCE_EXHAUSTED before any backend is touched, and counted as an HTTP request limited is.\n\nAssisted by LLM",
          "timestamp": "2026-12-25T11:28:44+01:00",
          "tree_id": "b41c15d8cf4ed1f1224a33ecac28acf8cd4cb216",
          "url": "https://github.com/epheo/portail/commit/ed10cdf4226dba8ab7e861a49ba8a9dd14d35dee"
        },
        "date": 1798196699403,
        "tool": "cargo",
        "benches": [
          {
            "name": "e2e_http_request_processing",
            "value": 603,
            "range": "± 36",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_auth_request",
            "value": 144,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_single_product_search",
            "value": 128,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_health_check_processing",
            "value": 51,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_404_route_processing",
            "value": 89,
            "range": "± 8",
            "unit": "ns/iter"
          },
          {
            "name": "throughput_simulation_1000_requests",
            "value": 335046,
            "range": "± 18497",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_simple_get",
            "value": 83,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_auth",
            "value": 108,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_with_cookies",
            "value": 106,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "latency_scenario_complex_path",
            "value": 103,
            "range": "± 10",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_request_weighted_backends",
            "value": 150,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_clean",
            "value": 159,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dotted",
            "value": 152,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_path_dot_segments",
            "value": 241,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_prefix_with_query",
            "value": 330,
            "range": "± 15",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_prefix",
            "value": 42,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "url_rewrite_full_path",
            "value": 19,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "e2e_analyze_redirect_full_value_query",
            "value": 341,
            "range": "± 23",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple",
            "value": 54,
            "range": "± 11",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical",
            "value": 116,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex",
            "value": 339,
            "range": "± 22",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_simple_repeated",
            "value": 56,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_typical_repeated",
            "value": 114,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_complex_repeated",
            "value": 350,
            "range": "± 20",
            "unit": "ns/iter"
          },
          {
            "name": "parse_malformed_request",
            "value": 13,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/100",
            "value": 78,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/500",
            "value": 145,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/1000",
            "value": 231,
            "range": "± 13",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/2000",
            "value": 391,
            "range": "± 27",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_request_size/parse_headers_fast/4000",
            "value": 691,
            "range": "± 50",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/GET",
            "value": 59,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/POST",
            "value": 58,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PUT",
            "value": 59,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/DELETE",
            "value": 57,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/PATCH",
            "value": 61,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/HEAD",
            "value": 59,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_method/parse_headers_fast/OPTIONS",
            "value": 58,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/0",
            "value": 52,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/1",
            "value": 59,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/2",
            "value": 75,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/3",
            "value": 65,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "parse_by_host_complexity/parse_headers_fast/4",
            "value": 67,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/clean",
            "value": 13,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dotted",
            "value": 16,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segments",
            "value": 91,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "normalize_path/dot_segment_params",
            "value": 13,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation",
            "value": 80,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "parse_headers_fast_allocation_test",
            "value": 79,
            "range": "± 7",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/100",
            "value": 51,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/1000",
            "value": 52,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_lookup_by_table_size/http_route_lookup/10000",
            "value": 52,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unknown_host",
            "value": 48,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "route_miss/unrouted_path",
            "value": 59,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_simple",
            "value": 43,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_complex",
            "value": 38,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "tcp_route_lookup",
            "value": 3,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "tls_sni_listener_select",
            "value": 63,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "tls_route_resolve_wildcard",
            "value": 93,
            "range": "± 4",
            "unit": "ns/iter"
          },
          {
            "name": "udp_route_miss",
            "value": 43,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/l4_round_robin_100",
            "value": 113,
            "range": "± 6",
            "unit": "ns/iter"
          },
          {
            "name": "backend_selection/http_weighted_4",
            "value": 7,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_creation",
            "value": 176,
            "range": "± 9",
            "unit": "ns/iter"
          },
          {
            "name": "backend_creation",
            "value": 44,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "add_http_route",
            "value": 616,
            "range": "± 187",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_hit",
            "value": 83,
            "range": "± 5",
            "unit": "ns/iter"
          },
          {
            "name": "path_matching_regex_miss",
            "value": 58,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_shared_scope",
            "value": 38,
            "range": "± 2",
            "unit": "ns/iter"
          },
          {
            "name": "http_route_lookup_own_and_shared",
            "value": 61,
            "range": "± 3",
            "unit": "ns/iter"
          },
          {
            "name": "route_table_build_1000_rules",
            "value": 1256334,
            "range": "± 85698",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_common_method",
            "value": 2,
            "range": "± 0",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_extension_method",
            "value": 13,
            "range": "± 1",
            "unit": "ns/iter"
          },
          {
            "name": "sniff_non_http",
            "value": 1,
            "range": "± 0",
            "unit": "ns/iter"
          }
        ]
      }
    ]
  }
}