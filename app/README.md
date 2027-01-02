# Project Cookbook app

A small desktop app (Tauri + React + TypeScript) to run beside Reaper: it keeps track of projects and their steps.

Needs Node.js, Rust and Tauri's OS prerequisites: https://tauri.app/start/prerequisites/
The minimum versions are in package.json (engines) and src-tauri/Cargo.toml (rust-version).

Then:

    cd app
    npm install
    npm run tauri dev                       # run with live reload
    npm run tauri build                     # release build and installer
    npm run tauri build -- --debug --no-bundle   # quick check that it compiles
