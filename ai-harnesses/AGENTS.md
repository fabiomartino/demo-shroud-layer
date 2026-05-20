# AGENTS.md — Project AI Instructions

## Language Policy
- All code, comments, and documentation must be in **English**.
- Conversational messages with the user follow their language.

## Code Style
- Write clean, readable code. Favor clarity over cleverness.
- Follow established conventions for the language/framework in use.
- No dead code — remove unused imports, variables, and functions.

## Git Commits
- Use conventional commits: `feat:`, `fix:`, `docs:`, `refactor:`, `test:`, `chore:`
- Never add "Co-Authored-By" or AI attribution to commits.
- Commit messages should be imperative mood: "Add feature", not "Added feature".

## Testing
- Write tests for new functionality.
- Do not modify existing tests unless the behavior intentionally changes.
- Run the full test suite before marking work as complete.

## Error Handling
- Never swallow errors silently.
- Use typed errors, not string comparisons.
- Add context to errors for debugging.

## Security
- Never commit secrets, tokens, or credentials.
- Use environment variables for configuration.
- Validate all external input.
