# Roles that are not files here

Some roles in `docs/AGENT_ROSTER.md` are not run from `.claude/agents/`.

- **Seer.** A seer reads the old code, so it is started inside the old repository and has
  no write access to this one. Its lesson cards are brought here by the lead and saved in
  `docs/lessons/`.
- **Second opinion, twin builder, reviewers and supervisor**, when they are ChatGPT models.
  Each gets its order as a written hand-off and returns a written result. The hand-off
  opens with who asked for the work and why (roster rule A9) and names the worktree, the
  files it may read and the files it may change.
- **Lead.** The lead is the session the owner talks to.

The guards in `.claude/settings.json` cover only Claude's tools. ChatGPT's tools need the
same three guards set up on their side, and none is called enforced until it has been
tried there (roster section 7).
