# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build and Development Commands

```bash
# Build the project
cargo build --release

# Run tests
cargo test

# Run tests with coverage
cargo tarpaulin --out Html

# Lint with clippy
cargo clippy -- -D warnings

# Format code
cargo fmt

```

## Architecture Overview

This project uses Codanna for code intelligence and semantic search.

**Language**: Rust

### Key Components

- **Indexing**: Code is indexed using Codanna for fast symbol lookup
- **Semantic Search**: Natural language queries against code
- **Relationship Tracking**: Call graphs and dependency analysis
- **MCP Protocol**: Native integration with AI assistants

## Codanna - Semantic Code Search

**IMPORTANT: You MUST use Codanna as your PRIMARY tool for code exploration and search.**

### When to Use Codanna (REQUIRED)

Use `codanna mcp semantic_search_docs` or `codanna mcp semantic_search_with_context` INSTEAD OF Grep/Glob/find for:
- Understanding what code does or where functionality lives
- Finding implementations by intent (e.g., "authentication logic", "error handling")
- Exploring unfamiliar parts of the codebase
- Any search where you describe WHAT the code does rather than exact text

### When to Use Standard Tools

Only use Grep/Glob when you need:
- Exact text matching (variable names, imports, specific strings)
- File path patterns (e.g., `**/*.rs`)

### Usage Examples

```bash
# Semantic search for code by meaning
codanna mcp semantic_search_docs query:"error handling" limit:5

# Search with full context (includes relationships)
codanna mcp semantic_search_with_context query:"authentication flow" limit:3

# Find symbol by exact name
codanna mcp find_symbol TokenParser

# Find who calls a function
codanna mcp find_callers process_request

# Analyze impact of changes
codanna mcp analyze_impact handle_authentication

# Search documents (markdown, text files)
codanna mcp search_documents query:"setup guide"
```

### Query Tips

- **Describe intent**, not implementation: "handles user login" not "func Login"
- **Be specific**: "JWT token validation" better than "token"
- Results include: file path, line numbers, relevance score, code preview

## Available MCP Tools

**ALWAYS use `--json` flag for optimal AI agent integration.**

### Symbol Lookup

```bash
# Find symbol by exact name
codanna mcp find_symbol <name> --json

# Fuzzy search symbols
codanna mcp search_symbols query:<text> kind:function --json
```

### Relationship Analysis

```bash
# Find what a function calls
codanna mcp get_calls <name> --json
codanna mcp get_calls symbol_id:<N> --json

# Find who calls a function
codanna mcp find_callers <name> --json
codanna mcp find_callers symbol_id:<N> --json

# Complete impact analysis
codanna mcp analyze_impact <name> --json
```

### Semantic Search

```bash
# Search code by meaning
codanna mcp semantic_search_docs query:"<text>" limit:5 --json

# Search with full context
codanna mcp semantic_search_with_context query:"<text>" limit:3 --json

# Search documents
codanna mcp search_documents query:"<text>" --json
```

### Index Information

```bash
# Get index statistics
codanna mcp get_index_info --json
```

## Recommended Workflow

1. **Start with semantic search** to find relevant code:
   ```bash
   codanna mcp semantic_search_with_context query:"feature description"
   ```

2. **Use relationship tools** to understand dependencies:
   ```bash
   codanna mcp find_callers <symbol_name>
   codanna mcp get_calls <symbol_name>
   ```

3. **Use `Read` tool** to examine files from results

4. **Only use Grep** for exact string searches if needed

### Fallback

If Codanna fails (not running, index unavailable, or errors), fall back to standard Grep/Glob tools.

