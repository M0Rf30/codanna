//! AI Agent Guidance File Generator
//!
//! Generates CLAUDE.md and AGENTS.md files with codebase-specific guidance
//! for AI assistants like Claude Code, Cursor, and Windsurf.
//!
//! The generator analyzes the project structure, build system, architecture,
//! and available MCP tools to create customized documentation.

use crate::{IndexError, Settings};
use std::fs;
use std::path::{Path, PathBuf};

/// Format options for guidance generation
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GuidanceFormat {
    /// Claude-specific format (CLAUDE.md)
    Claude,
    /// Generic agents format (AGENTS.md)
    Agents,
    /// Generate both formats
    All,
}

impl GuidanceFormat {
    /// Parse from string
    pub fn from_str(s: &str) -> Result<Self, String> {
        match s.to_lowercase().as_str() {
            "claude" => Ok(Self::Claude),
            "agents" => Ok(Self::Agents),
            "all" => Ok(Self::All),
            _ => Err(format!(
                "Unknown format '{}'. Use: claude, agents, or all",
                s
            )),
        }
    }
}

/// Options for guidance generation
#[derive(Debug, Clone)]
pub struct GeneratorOptions {
    /// Output directory for generated files
    pub output_dir: PathBuf,
    /// Format to generate
    pub format: GuidanceFormat,
    /// Include detailed MCP tool examples
    pub include_mcp_tools: bool,
    /// Include architecture diagrams
    pub include_diagrams: bool,
    /// Force overwrite existing files
    pub force: bool,
}

impl Default for GeneratorOptions {
    fn default() -> Self {
        Self {
            output_dir: PathBuf::from("."),
            format: GuidanceFormat::All,
            include_mcp_tools: true,
            include_diagrams: false,
            force: false,
        }
    }
}

/// Guidance file generator
pub struct GuidanceGenerator {
    settings: Settings,
    options: GeneratorOptions,
}

impl GuidanceGenerator {
    /// Create a new guidance generator
    pub fn new(settings: Settings, options: GeneratorOptions) -> Self {
        Self { settings, options }
    }

    /// Generate guidance files based on options
    pub fn generate(&self) -> Result<GeneratedFiles, IndexError> {
        let mut files = GeneratedFiles::default();

        match self.options.format {
            GuidanceFormat::Claude => {
                let path = self.generate_claude_md()?;
                files.claude_md = Some(path);
            }
            GuidanceFormat::Agents => {
                let path = self.generate_agents_md()?;
                files.agents_md = Some(path);
            }
            GuidanceFormat::All => {
                let claude_path = self.generate_claude_md()?;
                let agents_path = self.generate_agents_md()?;
                files.claude_md = Some(claude_path);
                files.agents_md = Some(agents_path);
            }
        }

        Ok(files)
    }

    /// Generate CLAUDE.md file
    fn generate_claude_md(&self) -> Result<PathBuf, IndexError> {
        let output_path = self.options.output_dir.join("CLAUDE.md");

        // Check if file exists and force flag
        if output_path.exists() && !self.options.force {
            return Err(IndexError::General(format!(
                "File {} already exists. Use --force to overwrite",
                output_path.display()
            )));
        }

        let content = self.build_claude_content();

        fs::write(&output_path, content).map_err(|e| {
            IndexError::General(format!("Failed to write {}: {}", output_path.display(), e))
        })?;

        Ok(output_path)
    }

    /// Generate AGENTS.md file
    fn generate_agents_md(&self) -> Result<PathBuf, IndexError> {
        let output_path = self.options.output_dir.join("AGENTS.md");

        // Check if file exists and force flag
        if output_path.exists() && !self.options.force {
            return Err(IndexError::General(format!(
                "File {} already exists. Use --force to overwrite",
                output_path.display()
            )));
        }

        let content = self.build_agents_content();

        fs::write(&output_path, content).map_err(|e| {
            IndexError::General(format!("Failed to write {}: {}", output_path.display(), e))
        })?;

        Ok(output_path)
    }

    /// Build CLAUDE.md content
    fn build_claude_content(&self) -> String {
        let mut content = String::new();

        // Header
        content.push_str("# CLAUDE.md\n\n");
        content.push_str(
            "This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.\n\n",
        );

        // Build and development commands
        content.push_str(&self.build_commands_section());

        // Architecture overview
        content.push_str(&self.build_architecture_section());

        // Codanna usage
        content.push_str(&self.build_codanna_usage_section());

        // MCP tools if enabled
        if self.options.include_mcp_tools {
            content.push_str(&self.build_mcp_tools_section());
        }

        // Workflow section
        content.push_str(&self.build_workflow_section());

        content
    }

    /// Build AGENTS.md content
    fn build_agents_content(&self) -> String {
        let mut content = String::new();

        // Header
        content.push_str("# AGENTS.md\n\n");
        content.push_str(
            "This file provides guidance for AI agents (Claude, Cursor, Windsurf, etc.) when working with this codebase.\n\n",
        );

        // General agent guidance
        content.push_str(&self.build_general_guidance_section());

        // Tool usage
        content.push_str(&self.build_codanna_usage_section());

        // Best practices
        content.push_str(&self.build_best_practices_section());

        content
    }

    /// Build commands section
    fn build_commands_section(&self) -> String {
        let mut section = String::new();

        section.push_str("## Build and Development Commands\n\n");
        section.push_str("```bash\n");

        // Detect build system
        if Path::new("Cargo.toml").exists() {
            section.push_str("# Build the project\n");
            section.push_str("cargo build --release\n\n");
            section.push_str("# Run tests\n");
            section.push_str("cargo test\n\n");
            section.push_str("# Run tests with coverage\n");
            section.push_str("cargo tarpaulin --out Html\n\n");
            section.push_str("# Lint with clippy\n");
            section.push_str("cargo clippy -- -D warnings\n\n");
            section.push_str("# Format code\n");
            section.push_str("cargo fmt\n\n");
        }

        // Check for other build files
        if Path::new("package.json").exists() {
            section.push_str("# Node.js project commands\n");
            section.push_str("npm install\n");
            section.push_str("npm test\n");
            section.push_str("npm run build\n\n");
        }

        if Path::new("Makefile").exists() {
            section.push_str("# Make commands available\n");
            section.push_str("make\n");
            section.push_str("make test\n");
            section.push_str("make clean\n\n");
        }

        section.push_str("```\n\n");

        section
    }

    /// Build architecture section
    fn build_architecture_section(&self) -> String {
        let mut section = String::new();

        section.push_str("## Architecture Overview\n\n");
        section
            .push_str("This project uses Codanna for code intelligence and semantic search.\n\n");

        // Detect language
        if Path::new("Cargo.toml").exists() {
            section.push_str("**Language**: Rust\n\n");
        }

        section.push_str("### Key Components\n\n");
        section.push_str("- **Indexing**: Code is indexed using Codanna for fast symbol lookup\n");
        section.push_str("- **Semantic Search**: Natural language queries against code\n");
        section.push_str("- **Relationship Tracking**: Call graphs and dependency analysis\n");
        section.push_str("- **MCP Protocol**: Native integration with AI assistants\n\n");

        section
    }

    /// Build Codanna usage section
    fn build_codanna_usage_section(&self) -> String {
        let mut section = String::new();

        section.push_str("## Codanna - Semantic Code Search\n\n");
        section.push_str("**IMPORTANT: You MUST use Codanna as your PRIMARY tool for code exploration and search.**\n\n");

        section.push_str("### When to Use Codanna (REQUIRED)\n\n");
        section.push_str("Use `codanna mcp semantic_search_docs` or `codanna mcp semantic_search_with_context` INSTEAD OF Grep/Glob/find for:\n");
        section.push_str("- Understanding what code does or where functionality lives\n");
        section.push_str("- Finding implementations by intent (e.g., \"authentication logic\", \"error handling\")\n");
        section.push_str("- Exploring unfamiliar parts of the codebase\n");
        section.push_str(
            "- Any search where you describe WHAT the code does rather than exact text\n\n",
        );

        section.push_str("### When to Use Standard Tools\n\n");
        section.push_str("Only use Grep/Glob when you need:\n");
        section.push_str("- Exact text matching (variable names, imports, specific strings)\n");
        section.push_str("- File path patterns (e.g., `**/*.rs`)\n\n");

        section.push_str("### Usage Examples\n\n");
        section.push_str("```bash\n");
        section.push_str("# Semantic search for code by meaning\n");
        section.push_str("codanna mcp semantic_search_docs query:\"error handling\" limit:5\n\n");
        section.push_str("# Search with full context (includes relationships)\n");
        section.push_str(
            "codanna mcp semantic_search_with_context query:\"authentication flow\" limit:3\n\n",
        );
        section.push_str("# Find symbol by exact name\n");
        section.push_str("codanna mcp find_symbol TokenParser\n\n");
        section.push_str("# Find who calls a function\n");
        section.push_str("codanna mcp find_callers process_request\n\n");
        section.push_str("# Analyze impact of changes\n");
        section.push_str("codanna mcp analyze_impact handle_authentication\n\n");
        section.push_str("# Search documents (markdown, text files)\n");
        section.push_str("codanna mcp search_documents query:\"setup guide\"\n");
        section.push_str("```\n\n");

        section.push_str("### Query Tips\n\n");
        section.push_str("- **Describe intent**, not implementation: \"handles user login\" not \"func Login\"\n");
        section.push_str("- **Be specific**: \"JWT token validation\" better than \"token\"\n");
        section.push_str(
            "- Results include: file path, line numbers, relevance score, code preview\n\n",
        );

        section
    }

    /// Build MCP tools section
    fn build_mcp_tools_section(&self) -> String {
        let mut section = String::new();

        section.push_str("## Available MCP Tools\n\n");
        section.push_str("**ALWAYS use `--json` flag for optimal AI agent integration.**\n\n");

        section.push_str("### Symbol Lookup\n\n");
        section.push_str("```bash\n");
        section.push_str("# Find symbol by exact name\n");
        section.push_str("codanna mcp find_symbol <name> --json\n\n");
        section.push_str("# Fuzzy search symbols\n");
        section.push_str("codanna mcp search_symbols query:<text> kind:function --json\n");
        section.push_str("```\n\n");

        section.push_str("### Relationship Analysis\n\n");
        section.push_str("```bash\n");
        section.push_str("# Find what a function calls\n");
        section.push_str("codanna mcp get_calls <name> --json\n");
        section.push_str("codanna mcp get_calls symbol_id:<N> --json\n\n");
        section.push_str("# Find who calls a function\n");
        section.push_str("codanna mcp find_callers <name> --json\n");
        section.push_str("codanna mcp find_callers symbol_id:<N> --json\n\n");
        section.push_str("# Complete impact analysis\n");
        section.push_str("codanna mcp analyze_impact <name> --json\n");
        section.push_str("```\n\n");

        section.push_str("### Semantic Search\n\n");
        section.push_str("```bash\n");
        section.push_str("# Search code by meaning\n");
        section.push_str("codanna mcp semantic_search_docs query:\"<text>\" limit:5 --json\n\n");
        section.push_str("# Search with full context\n");
        section.push_str(
            "codanna mcp semantic_search_with_context query:\"<text>\" limit:3 --json\n\n",
        );
        section.push_str("# Search documents\n");
        section.push_str("codanna mcp search_documents query:\"<text>\" --json\n");
        section.push_str("```\n\n");

        section.push_str("### Index Information\n\n");
        section.push_str("```bash\n");
        section.push_str("# Get index statistics\n");
        section.push_str("codanna mcp get_index_info --json\n");
        section.push_str("```\n\n");

        section
    }

    /// Build workflow section
    fn build_workflow_section(&self) -> String {
        let mut section = String::new();

        section.push_str("## Recommended Workflow\n\n");
        section.push_str("1. **Start with semantic search** to find relevant code:\n");
        section.push_str("   ```bash\n");
        section.push_str(
            "   codanna mcp semantic_search_with_context query:\"feature description\"\n",
        );
        section.push_str("   ```\n\n");

        section.push_str("2. **Use relationship tools** to understand dependencies:\n");
        section.push_str("   ```bash\n");
        section.push_str("   codanna mcp find_callers <symbol_name>\n");
        section.push_str("   codanna mcp get_calls <symbol_name>\n");
        section.push_str("   ```\n\n");

        section.push_str("3. **Use `Read` tool** to examine files from results\n\n");

        section.push_str("4. **Only use Grep** for exact string searches if needed\n\n");

        section.push_str("### Fallback\n\n");
        section.push_str("If Codanna fails (not running, index unavailable, or errors), fall back to standard Grep/Glob tools.\n\n");

        section
    }

    /// Build general guidance section
    fn build_general_guidance_section(&self) -> String {
        let mut section = String::new();

        section.push_str("## General Guidance\n\n");
        section.push_str("This codebase uses Codanna for code intelligence. Codanna provides:\n\n");
        section
            .push_str("- **Semantic search**: Find code by what it does, not just text matching\n");
        section.push_str("- **Relationship tracking**: Understand call graphs and dependencies\n");
        section.push_str("- **Symbol lookup**: Fast, accurate symbol resolution\n");
        section
            .push_str("- **Impact analysis**: See what changes affect before modifying code\n\n");

        section
    }

    /// Build best practices section
    fn build_best_practices_section(&self) -> String {
        let mut section = String::new();

        section.push_str("## Best Practices\n\n");
        section.push_str("### Code Exploration\n\n");
        section.push_str("1. Always start with Codanna semantic search\n");
        section.push_str("2. Use relationship tools to understand context\n");
        section.push_str("3. Read actual code files only when needed\n");
        section.push_str("4. Use grep only for exact text matching\n\n");

        section.push_str("### Making Changes\n\n");
        section.push_str("1. Use `analyze_impact` before modifying code\n");
        section.push_str("2. Check `find_callers` to understand usage\n");
        section.push_str("3. Review dependencies with `get_calls`\n");
        section.push_str("4. Test changes thoroughly\n\n");

        section.push_str("### Performance\n\n");
        section.push_str("- Codanna searches are fast (<10ms for most queries)\n");
        section.push_str("- Use `--json` flag for structured output\n");
        section.push_str("- Limit results with `limit:N` parameter\n");
        section.push_str("- Cache frequently accessed symbols\n\n");

        section
    }
}

/// Result of guidance generation
#[derive(Debug, Default)]
pub struct GeneratedFiles {
    /// Path to generated CLAUDE.md (if generated)
    pub claude_md: Option<PathBuf>,
    /// Path to generated AGENTS.md (if generated)
    pub agents_md: Option<PathBuf>,
}

impl GeneratedFiles {
    /// Check if any files were generated
    pub fn is_empty(&self) -> bool {
        self.claude_md.is_none() && self.agents_md.is_none()
    }

    /// Get list of generated file paths
    pub fn paths(&self) -> Vec<&Path> {
        let mut paths = Vec::new();
        if let Some(ref path) = self.claude_md {
            paths.push(path.as_path());
        }
        if let Some(ref path) = self.agents_md {
            paths.push(path.as_path());
        }
        paths
    }
}
