# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Project Overview

This is a Dioxus fullstack Rust application named "americano" that supports multiple deployment platforms (desktop, web, mobile). The app uses Dioxus 0.6.0 with router and fullstack features enabled.

## Development Commands

### Serving the Application
```bash
# Default development server (desktop platform)
dx serve --platform desktop

# Web platform
dx serve --platform web

# Mobile platform
dx serve --platform mobile
```

### Build Commands
```bash
# Build for desktop (default)
cargo build --features desktop

# Build for web
cargo build --features web

# Build for mobile
cargo build --features mobile
```

### Linting
```bash
cargo clippy
```

## Architecture

### Project Structure
- **src/main.rs**: Application entry point defining routes and main App component
- **src/components/**: Shared reusable components (Hero, Echo)
- **src/views/**: Route-specific components (Home, Blog, Navbar layout)
- **assets/**: Static assets (favicon, CSS, etc.)

### Routing System
The app uses Dioxus router with a `Route` enum defining:
- `/` - Home page with Navbar layout
- `/blog/:id` - Blog posts with dynamic ID parameter
- Layout wrapper (`Navbar`) applied to all routes

### Component Organization
- Components are organized in modules with re-exports via mod.rs files
- Views contain layout and page components
- Shared components are in the components module
- Each component should be annotated with `#[component]`

### Asset Management
Assets are loaded using the `asset!` macro which handles:
- Path resolution relative to crate root
- Automatic minification for CSS/JS
- Platform-specific bundling

### Platform Features
The project uses conditional compilation with features:
- `desktop`: Dioxus desktop features
- `web`: Dioxus web features
- `mobile`: Dioxus mobile features
- Default feature is `desktop`

## Development Notes

### Clippy Configuration
The project includes custom Clippy rules in `clippy.toml` specifically for Dioxus development, preventing common async/await issues with:
- `GenerationalRef` and `GenerationalRefMut`
- `dioxus_signals::Write`

These should not be held across await points as they can cause borrow failures.

### Build Profiles
- `wasm-dev`: Optimized for WASM development builds
- `server-dev`: For server-side development
- `android-dev`: Android-specific development builds