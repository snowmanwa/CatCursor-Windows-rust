# ChasePaw Setup

The app is built natively for Windows x64 or ARM64. The Inno Setup 6.7.4 bootstrapper itself is x86; on Windows ARM64 it uses Windows' app emulation. Setup uses per-user privileges, an architecture gate, and the same exact tested standalone binary. It does not delete preferences or cache, and only removes startup entries whose target and arguments match its own installed executable. Third-party license notices are bundled.

Build tooling: Inno Setup 6.7.4, pinned official installer SHA-256 and [source license](https://github.com/jrsoftware/issrc/blob/c2913c993858a781fcb455bac8b8949c1c366cb8/license.txt). The pinned Simplified Chinese translation was contributed by Zhenghan Yang (kira-96); MIT license retained. This project distributes the free ChasePaw installer (formerly CatCursor Rust); commercial uses should review the [compiler's licensing guidance](https://jrsoftware.org/isinfo.php). The compiler and translation are build-time inputs, not installed runtime dependencies.

The stable internal AppId, installed executable and legacy installation directory are intentionally unchanged to support upgrades from v0.9.5.

## Repository rename transition

The v1.3 bridge must be built and released under the still-working
`snowmanwa/CatCursor-Windows-rust` location before the repository is renamed. The
Setup publisher, update-information and support links are selected from the
actual GitHub.com Actions repository name only after checking immutable
repository ID `1516715242`. The same rule accepts the future
`snowmanwa/ChasePaw` name without changing AppId, executable, architecture,
installation directory, startup identity or safe pointer recovery. Existing
installed old URLs redirect after rename; a later Setup from the renamed
repository writes the new canonical URLs. For local (not official) builds,
`Build-Setup.ps1 -PublisherRepository snowmanwa/ChasePaw` can be supplied **after** the
new address exists; otherwise the default is the old address. Historical independent resolver and installer QA is preserved at the [pinned development archive](https://github.com/snowmanwa/CatCursor-Windows-rust/tree/4711dff977111a40b1cafa355cd7961e97c2d985/installer); it is not part of the public product tree.
