# TASK-003 acceptance (classifier endpoint must be loopback)
1. Loopback http hosts (127.0.0.1, localhost, [::1]) and file:// are accepted.
2. Any other host, https, and look-alike hosts such as 127.0.0.1.evil.example are rejected.
3. SystemOneClient::from_env returns None for a non-loopback endpoint (the deterministic fallback runs).
4. cargo test passes.
