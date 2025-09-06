#!/usr/bin/env bun
const { $, argv, file, write } = Bun;

const [,,opt] = argv;

await $`mkdir -p dist`;

if(opt === "release") {
    await $`cargo build --target wasm32-unknown-unknown --release`;
    await $`wasm-opt target/wasm32-unknown-unknown/release/life.wasm -Oz --strip-debug --vacuum --dce -o dist/release.wasm`
} else {
    await $`cargo build --target wasm32-unknown-unknown`;
    await write("dist/debug.wasm", file("target/wasm32-unknown-unknown/debug/life.wasm"));
}
