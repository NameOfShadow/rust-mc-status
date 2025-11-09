# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [2.0.0] - 2025-11-09

### Major Release

This is a major release with significant new features, performance improvements, and enhanced documentation.
All changes are backward compatible - no breaking changes from version 1.1.1.

### Added
- **SRV DNS Lookup Support**: Automatic SRV record resolution for Java Edition servers
  - Queries `_minecraft._tcp.{hostname}` for SRV records when port is not specified
  - Mimics official Minecraft client behavior
  - Caches SRV lookup results for 5 minutes to improve performance
  - Skips SRV lookup when port is explicitly specified in address
- **Performance Optimizations**:
  - Global cached DNS resolver (reused across all queries)
  - Optimized resolver configuration (cache size, TTL settings)
  - Pre-allocated buffers for better memory efficiency
  - Connection pooling improvements
- **Enhanced Documentation**:
  - Comprehensive English documentation for all public APIs
  - Usage examples in all doc comments
  - Detailed error documentation with examples
  - Module-level documentation with examples
- **New Examples**:
  - `basic_usage.rs` - Basic server status queries and error handling
  - `advanced_usage.rs` - Advanced features including batch queries, plugins, mods, and favicons
  - `srv_lookup_example.rs` - Detailed demonstration of SRV record lookup
  - `performance_test.rs` - Performance benchmarking and speed tests
  - `cache_management.rs` - Cache management and statistics demonstration
- **New Helper Methods**:
  - `ServerStatus::players()` - Get player count information
  - `ServerData::players()` - Get player count from server data
  - `McClient::max_parallel()` - Get the maximum number of parallel queries
  - `McClient::timeout()` - Get the request timeout
  - `McClient::clear_dns_cache()` - Clear DNS cache
  - `McClient::clear_srv_cache()` - Clear SRV record cache
  - `McClient::clear_all_caches()` - Clear all caches
  - `McClient::cache_stats()` - Get cache statistics
  - `McClient::resolve_dns_timed(host, port)` - Resolve DNS and measure resolution time (useful for cache benchmarking)
  - `McClient::is_online(address, edition)` - Quick check if server is online
- **New Types**:
  - `CacheStats` - Cache statistics structure
- **CHANGELOG.md**: Added comprehensive changelog file

### Changed
- **Improved Error Messages**: More descriptive error messages for better debugging
- **Better Code Organization**: 
  - Constants for all magic numbers
  - Clear separation of public and private methods
  - Improved code structure and readability
- **Documentation Updates**:
  - Updated README.md with SRV lookup information and examples
  - Updated README.ru.md with Russian translations
  - Added performance section to documentation
  - Enhanced API documentation with more examples
  - All examples now use English output
- **Comprehensive API Documentation** (cargo doc improvements):
  - Detailed parameter descriptions with format examples for all methods
  - Complete return value documentation with field explanations
  - Comprehensive error documentation with specific error type references
  - Practical code examples for every public method
  - Performance notes and recommendations where applicable
  - Enhanced field documentation for all structs with examples
  - Improved `cargo doc` output with better examples and explanations

### Performance
- DNS resolver is now cached globally and reused
- SRV lookup results are cached for 5 minutes
- Optimized buffer allocations
- Reduced memory allocations in hot paths
- Improved connection handling

### Documentation
- All public APIs now have comprehensive documentation
- Examples added to all major functions and methods
- Error types documented with usage examples
- Module documentation with usage patterns

## [1.1.1] - 2025-11-09

### Added
- SRV DNS Lookup Support
- Performance Optimizations
- Enhanced Documentation
- New Examples
- New Helper Methods

## [1.0.3] - Previous Version

### Features
- Dual protocol support (Java Edition and Bedrock Edition)
- Async/await support with Tokio
- Batch queries with configurable concurrency
- DNS caching
- Structured data with serde serialization
- Favicon handling
- Robust error handling
- Extended information (plugins, mods, DNS)

### Known Issues
- No SRV record support
- DNS resolver created for each query
- Limited documentation

## [Unreleased]

### Planned
- Support for additional Minecraft protocol versions
- Enhanced DNS query options
- More configuration options for timeouts and retries
- WebSocket support for real-time status updates

---

## Version History

- **2.0.0** (2025-11-09): Major release with SRV DNS lookup, performance optimizations, enhanced documentation
- **1.1.1** (2025-11-09): Added SRV DNS lookup, performance optimizations, enhanced documentation
- **1.0.3** (Previous): Initial release with basic functionality

## Migration Guide

### From 1.1.1 to 2.0.0

No breaking changes! The update is fully backward compatible. Simply update your dependency version:

```toml
[dependencies]
rust-mc-status = "2.0.0"
```

### From 1.0.3 to 2.0.0

No breaking changes! The update is fully backward compatible.

#### New Features

**SRV DNS Lookup**:
- When pinging Java servers without an explicit port, SRV lookup is now performed automatically
- To disable SRV lookup, specify the port explicitly: `"server.com:25565"`
- SRV lookup results are cached for performance

**New Helper Methods**:
```rust
// Old way
match status.data {
    ServerData::Java(java) => {
        let online = java.players.online;
        let max = java.players.max;
    }
    ServerData::Bedrock(bedrock) => {
        let online = bedrock.online_players.parse().unwrap();
        let max = bedrock.max_players.parse().unwrap();
    }
}

// New way
if let Some((online, max)) = status.players() {
    println!("Players: {}/{}", online, max);
}
```

#### Performance Improvements

- DNS resolver is now cached globally (no need to change your code)
- SRV lookup results are cached (automatic)
- Better memory efficiency (automatic)

#### Documentation

- All APIs now have comprehensive documentation
- Check the updated README for new examples
- See examples/ directory for usage patterns

---

## Contributing

When adding new features or making changes, please update this changelog:

1. Add your changes under the `[Unreleased]` section
2. Follow the format: `Added`, `Changed`, `Deprecated`, `Removed`, `Fixed`, `Security`
3. When releasing, move `[Unreleased]` to a new version section
4. Update the version date
5. Add migration guide if there are breaking changes

---

## Links

- [GitHub Repository](https://github.com/NameOfShadow/rust-mc-status)
- [Crates.io](https://crates.io/crates/rust-mc-status)
- [Documentation](https://docs.rs/rust-mc-status)
