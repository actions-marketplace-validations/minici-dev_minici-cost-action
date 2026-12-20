# TASK-005 acceptance (cache classifier availability with a health probe)
1. Before a classifier POST, GET {base}/health runs via curl with --max-time 0.3.
2. A 2xx or 404 answer means reachable; anything else (including unreachable, 000) skips the POST and returns None.
3. The result is cached for 30 s in a process-wide OnceLock<Mutex<Option<(bool, Instant)>>>.
4. Test classifier_health_probe_is_cached: against 127.0.0.1:9 the second call returns in under 500 ms.
5. cargo test passes (75 unit, 20 integration).
