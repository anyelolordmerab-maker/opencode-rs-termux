# Third-party notices

This repository studies and may vendor code from the following MIT-licensed
projects. The pinned commits are the ones analyzed on 2026-12-03.

## Eternal130/OpenCode-Rust

- Source: https://github.com/Eternal130/OpenCode-Rust
- Commit: `cf5d0754c359660e43cc2036bed41fc8ced8066b`
- License: MIT
- Copyright: Copyright (c) 2026 The opencode-rust contributors
- Use: primary donor for the OpenCode v2.4.3 server core.
- Fetch: `scripts/fetch-eternal130.sh` (pins the commit above; source is not
  committed to keep this repository small).

## anomalyco/opencode `packages/cli-rs`

- Source: https://github.com/anomalyco/opencode
- Tag: `v2.4.3`
- Commit: `4e517ca4987fd57daffef1b47dd16c31c165b114`
- License: MIT
- Use: canonical Rust CLI + TUI client (`opencode-native`) for v2.4.3.
- Note: the TypeScript server remains upstream; `cli-rs` is a client, not a
  replacement for the Rust server.

## vakandi/opencode-rust

- Source: https://github.com/vakandi/opencode-rust
- Commit: `f42f20151f8eccefe4d2ea92f55955b7ee9e3ff1`
- License: MIT
- Copyright: Copyright (c) 2025 opencode; Copyright (c) 2026 ChrisFeldmeier
- Use: architecture, session/storage/tool/provider/MCP/LSP and test reference.

## ChrisFeldmeier/OpenCodeRust

- Source: https://github.com/ChrisFeldmeier/OpenCodeRust
- Commit: `618c4b920c52af19231ce93ec5259afc2f40185a`
- License: MIT
- Copyright: Copyright (c) 2025 opencode; Copyright (c) 2026 ChrisFeldmeier
- Use: secondary reference and test/architecture comparison.

## MIT license text

Permission is hereby granted, free of charge, to any person obtaining a copy of
this software and associated documentation files (the "Software"), to deal in
the Software without restriction, including without limitation the rights to
use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of
the Software, and to permit persons to whom the Software is furnished to do so,
subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
