RUSTFLAGS='-C target-feature=+crt-static -C target-cpu=x86-64-v3' cargo build --release --target x86_64-unknown-linux-gnu
