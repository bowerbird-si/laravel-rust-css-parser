# laravel-rust-css-parser

Rust port of `sabberworm/php-css-parser` v9.5.0: CSS parser, document AST, mutation API, selector specificity, and `OutputFormat` renderer with bounded limits.

`laravel-rust-css-parser` provides a framework-free core crate (`laravel-rust-css-parser-core`) and a Laravel for Rust adapter (`laravel-rust-css-parser`) with typed configuration and a service provider.

| If you want to... | Read |
| --- | --- |
| Install the crate, parse your first stylesheet, and register the provider | [Getting started](getting-started.md) |
| Work with the AST, selectors, specificity, values, and `OutputFormat` | [Parsing, AST, and rendering](parsing-and-ast.md) |
| Copy end-to-end recipes for common CSS processing tasks | [Cookbook](cookbook.md) |
| Configure `CSS_PARSER_*` environment keys and handle error variants | [Configuration and errors](configuration.md) |
| Move code from PHP `sabberworm/php-css-parser` v9.5.0 to Rust | [Migrating from PHP](migrating-from-php.md) |
| Diagnose strict parse errors, encoding failures, and output exceptions | [Troubleshooting](troubleshooting.md) |
| Review trust boundaries, resource limits, and fuzz targets | [Security](security.md) |

Community package, not affiliated with Laravel.
