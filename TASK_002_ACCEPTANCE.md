# TASK-002 acceptance (shim default port)
1. tools/jev_systemone_server.py --port defaults to 11435, the port the Rust client uses (jev.rs).
2. A test reads the default from the source and fails while it is 8788.
3. cargo test still passes.
