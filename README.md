<!-- HERO -->
<p align="center">
  <img src="./assets/banner.svg" alt="rusty-learner — Learning Rust. One system at a time." width="100%" />
</p>

<p align="center">
  <a href="https://www.rust-lang.org/">
    <img src="https://img.shields.io/badge/Rust-Systems_Programming-E88B53?style=for-the-badge&logo=rust&logoColor=white&labelColor=181B21" alt="Rust" />
  </a>
  <a href="https://github.com/adithya-subramani/rusty-learner/pulse">
    <img src="https://img.shields.io/github/commit-activity/w/adithya-subramani/rusty-learner?style=for-the-badge&label=Weekly%20Commits&color=E88B53&labelColor=181B21" alt="Weekly commits" />
  </a>
  <img src="https://img.shields.io/badge/Status-Active_Development-75B798?style=for-the-badge&labelColor=181B21" alt="Active development" />
</p>

<p align="center">
  <b>NETWORKING &nbsp; / &nbsp; SYSTEMS &nbsp; / &nbsp; DEVELOPER TOOLS</b>
</p>

---

## 01 / The journey

Learning Rust by building things.

A hands-on engineering journal exploring Rust through
progressively more complex projects — from basic programs
and concurrent network servers to practical developer
tools and graphical applications.

The focus is on understanding how systems work, measuring
their behaviour, and turning that knowledge into useful software.

<p align="center">
  <img src="./assets/journey.svg" alt="Rust learning journey" width="100%" />
</p>

## 02 / Projects

| ID | Project | Concepts | Status |
|:--:|:--------|:---------|:------:|
| `01` | [Hello World](./01-hello_world) | Toolchain, Cargo | ![Complete](https://img.shields.io/badge/Complete-238636?style=flat-square) |
| `02` | [Guessing Game](./02-guessing_game) | Parsing, control flow, crates | ![Complete](https://img.shields.io/badge/Complete-238636?style=flat-square) |
| `03` | [TCP Echo Server](./03-echo_server) | Sockets, threads, blocking I/O | ![Complete](https://img.shields.io/badge/Complete-238636?style=flat-square) |
| `04` | [Async Echo Server](./04-async_echo_server) | Tokio, async/await | ![Complete](https://img.shields.io/badge/Complete-238636?style=flat-square) |
| `05` | [Bidirectional Proxy](./05-bidirectional_proxy) | TCP forwarding, streams | ![Complete](https://img.shields.io/badge/Complete-238636?style=flat-square) |
| `06` | [HTTP Experiment](./06-http_proxy) | Hyper, HTTP request handling | ![Complete](https://img.shields.io/badge/Complete-238636?style=flat-square) |
| `07` | [killrs](./07-killrs) | Processes, sockets, CLI design | ![Building](https://img.shields.io/badge/Building-E88B53?style=flat-square) |
| `08` | Flappy Bird | Game loops, physics, rendering | ![Planned](https://img.shields.io/badge/Planned-555B66?style=flat-square) |

## 03 / Featured project

<p align="center">
  <img src="./assets/killrs-demo.svg" alt="killrs terminal demonstration" width="100%" />
</p>

### killrs — Free your ports.

A developer-friendly CLI designed to simplify port inspection
and process termination across operating systems.

No more remembering platform-specific combinations of
`netstat`, `lsof`, `kill`, and `taskkill`.

```sh
killrs 8080
killrs 8080 3000 --dry-run
killrs 8080 --yes
```

**Current capabilities**

- TCP listener and process discovery
- Process metadata inspection
- Multiple-port support
- Interactive confirmation
- Dry-run mode
- Process identity and port ownership revalidation
- Preliminary protected-process safeguards
- Automatic listener release verification

> Windows prototype functional. Cross-platform validation
> and additional safety hardening are in progress.

[Explore killrs](./07-killrs)

## 04 / Engineering experiments

### EXP-001 — Blocking vs asynchronous networking

<p align="center">
  <img src="./assets/benchmark-001.svg" alt="TCP concurrency benchmark: 500 idle connections" width="100%" />
</p>

An experiment comparing the resource consumption of
three TCP echo server implementations.

| Implementation | Threads | Resident memory |
|:---------------|--------:|----------------:|
| Thread per connection | 501 | 17.16 MiB |
| Tokio multi-threaded | 9 | 6.51 MiB |
| Tokio single-threaded | 4 | 5.64 MiB |

The single-threaded asynchronous implementation reduced
resident memory consumption by approximately **67.1%**
compared to the blocking implementation.

> Environment: Windows, 500 idle TCP clients.
> Local experimental measurements, not production benchmarks.

## 05 / Technology

<p align="center">
  <img src="https://img.shields.io/badge/Rust-181B21?style=for-the-badge&logo=rust&logoColor=E88B53" alt="Rust" />
  <img src="https://img.shields.io/badge/Tokio-181B21?style=for-the-badge" alt="Tokio" />
  <img src="https://img.shields.io/badge/Hyper-181B21?style=for-the-badge" alt="Hyper" />
  <img src="https://img.shields.io/badge/Clap-181B21?style=for-the-badge" alt="Clap" />
  <img src="https://img.shields.io/badge/Cargo-181B21?style=for-the-badge&logo=rust&logoColor=E88B53" alt="Cargo" />
</p>

## 06 / Getting started

Each numbered directory is an independent Cargo package.

**Prerequisites:** Rust and Cargo.

```sh
git clone https://github.com/adithya-subramani/rusty-learner.git
cd rusty-learner
```

Run any project:

```sh
cd 02-guessing_game
cargo run
```

Run the port utility:

```sh
cd 07-killrs
cargo run -- 8080 --dry-run
```

Networking experiments use local ports and can generally
be stopped with `Ctrl+C`.

## 07 / Roadmap

- [x] Rust fundamentals
- [x] Blocking TCP networking
- [x] Asynchronous TCP networking
- [x] Bidirectional stream forwarding
- [x] HTTP request handling
- [ ] Complete and release killrs
- [ ] Build Flappy Bird in Rust
- [ ] Build a modern HTTP debugging and interception proxy

### The endgame

Build a lightweight, modern alternative to traditional
HTTP debugging and interception tools, with Rust at its core.

## 08 / Development activity

<p align="center">
  <a href="https://github.com/adithya-subramani/rusty-learner/pulse">
    <img src="./assets/activity.svg"
         alt="Repository development activity"
         width="100%" />
  </a>
</p>

---

<p align="center">
  <sub>BUILT TO LEARN. LEARNED BY BUILDING.</sub>
  <br />
  <sub>Rust · Systems Engineering · One project at a time.</sub>
</p>
