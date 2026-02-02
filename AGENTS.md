# AGENTS.md

This file provides guidance for AI agents (Claude, Cursor, Windsurf, etc.) when working with this codebase.

## General Guidance

This codebase uses Codanna for code intelligence. Codanna provides:

- **Semantic search**: Find code by what it does, not just text matching
- **Relationship tracking**: Understand call graphs and dependencies
- **Symbol lookup**: Fast, accurate symbol resolution
- **Impact analysis**: See what changes affect before modifying code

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

## Best Practices

### Code Exploration

1. Always start with Codanna semantic search
2. Use relationship tools to understand context
3. Read actual code files only when needed
4. Use grep only for exact text matching

### Making Changes

1. Use `analyze_impact` before modifying code
2. Check `find_callers` to understand usage
3. Review dependencies with `get_calls`
4. Test changes thoroughly

### Performance

- Codanna searches are fast (<10ms for most queries)
- Use `--json` flag for structured output
- Limit results with `limit:N` parameter
- Cache frequently accessed symbols

