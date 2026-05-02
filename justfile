alias fmt := format

run:
    cargo pgrx run

test:
    cargo pgrx test

regress:
    cargo pgrx regress

format:
    cargo fmt

lint:
    cargo clippy
