#!/bin/bash
rm *.csv
cargo run --example training --features="tracing"
gnuplot -p training.gnuplot