# TASK-001 acceptance (pin the ollaya wire contract)
1. A fixture file holds the primary /v1/systemone response shape.
2. A Rust test parses that fixture with parse_systemone_choice_response and gets the expected choice and score.
3. Changing the parser so the fixture fails to parse makes the test fail.
4. cargo test passes.
