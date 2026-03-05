# Sysproxy

Cross-platform system proxy get/set for HTTP, HTTPS, and SOCKS proxies.

## Usage

```rust
use netru::{Sysproxy, Autoproxy};
```

### Manual Proxy

```rust
use netru::Sysproxy;

// Enable from a "host:port" string
Sysproxy::enable("127.0.0.1:7890")?;

// Check if proxy is currently enabled
let on = Sysproxy::check()?;

// Disable (preserves host/port settings)
Sysproxy::disable()?;

// Full control
let proxy = Sysproxy::get_system_proxy()?;
println!("enabled={} host={} port={}", proxy.enable, proxy.host, proxy.port);

Sysproxy {
    enable: true,
    host: "127.0.0.1".into(),
    port: 7890,
    bypass: "localhost,127.0.0.1/8".into(),
}.set_system_proxy()?;
```

### Auto-Proxy (PAC)

```rust
use netru::Autoproxy;

// Set a PAC URL
Autoproxy {
    enable: true,
    url: "http://example.com/proxy.pac".into(),
}.set_auto_proxy()?;

// Read current PAC setting
let auto = Autoproxy::get_auto_proxy()?;
println!("url={} enabled={}", auto.url, auto.enable);
```

## API

```rust
// Sysproxy
Sysproxy::get_system_proxy() -> Result<Sysproxy>
Sysproxy::set_system_proxy(&self) -> Result<()>
Sysproxy::is_support() -> bool
Sysproxy::check() -> Result<bool>            // is proxy currently enabled?
Sysproxy::enable(addr: &str) -> Result<()>   // enable from "host:port"
Sysproxy::disable() -> Result<()>            // disable, preserve settings

// Autoproxy
Autoproxy::get_auto_proxy() -> Result<Autoproxy>
Autoproxy::set_auto_proxy(&self) -> Result<()>
Autoproxy::is_support() -> bool
```

## Platform Support

| Platform | Backend |
|----------|---------|
| macOS | `networksetup` |
| Windows | `WinInet` API + registry |
| Linux (GNOME) | `gsettings` |
| Linux (KDE) | `kreadconfig5/6` + `kwriteconfig5/6` |
