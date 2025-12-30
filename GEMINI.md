# BotForge (Spec-driven)

Follow Spec-Kit workflow strictly:
1) update .specify/spec.md
2) update .specify/plan.md
3) create/extend .specify/tasks/*.md
4) implement tasks one by one with tests

Rules:
- Rust-first. Deterministic replay + paper trading default.
- Never promise profit. Focus on testability, safety gates, observability.
- Keep secrets out of logs. No key handling in code by default.
- Explain changes in terms of spec + plan + tasks.