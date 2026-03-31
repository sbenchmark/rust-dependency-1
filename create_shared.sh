#!/bin/sh
rustc --crate-type=cdylib src/lib.rs -o target/rust-dependency-1.so
