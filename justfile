# Minimal developer workflow

default:
    @just --list

fmt:
    cargo fmt

check:
    cargo check

test:
    cargo test

build:
    cargo build --release

run *args:
    cargo run -- {{args}}
