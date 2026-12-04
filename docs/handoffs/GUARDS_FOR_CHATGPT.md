# Hand-off: the three guards on ChatGPT's side

**For ChatGPT, in whatever tool it uses to work on this repository. Written 2026-12-04 by the
lead, on the owner's word.**

## Who is asking, and why

The owner is rebuilding Verity, his desktop publishing program, part by part in a new
repository called `verity-rebuild`. Agents from two model families work on it: Claude and
ChatGPT. Either family may build a part or review the other's (agent roster, rules A3 and
A3a). The roster's section 7 says three guards run as hooks, so that they do not depend on
any agent behaving well, and that a guard is not called enforced until it has been tried
through the real tools of both families. The three now work on Claude's side and have been
tried there. This hand-off asks for the same three on yours.

## What you are given

The attached zip, `verity-rebuild-05a5b8e.zip`, is the whole repository at commit `05a5b8e`.

Read these first:

- `docs/AGENT_ROSTER.md`: section 2 (rules A3, A7, A10) and section 7 (the guards).
- `docs/BUILD_GUIDE.md`: rules A2 (who may read old code) and B7 (a running gate).
- `docs/proofs/GUARD_TRIALS.md`: how Claude's guards were tried, what they caught, and their
  known limits.
- `xtask/src/hook.rs` and `xtask/src/main.rs`: the guard program. `.claude/settings.json`:
  how Claude's tooling calls it.

## The three guards

1. **Old code.** No ChatGPT agent reads, searches, lists or runs anything in the folders
   that hold the old code and old notes. The six folder names are the list `OLD_PLACES` in
   `xtask/src/hook.rs`; they are written there in pieces so the file does not itself name
   them. A name counts in any letter case, in a relative or absolute path, with either
   slash, with or without a trailing slash, and as a bare word in a shell command. The one
   exception is a ChatGPT agent run as the supervisor (roster A10); say how your tooling
   would let that one role through and keep it from every other.
2. **A running gate.** While the file `target/gate.lock` exists in a worktree, a gate is
   running there. Then no ChatGPT agent changes a file in that worktree, except under its
   `target/` folder, where the gate writes its logs. Every shell command whose working
   folder is in that worktree is blocked too, `target/` included (guide B7, ruled
   2026-12-03). Other worktrees and folders outside the repository are not affected.
3. **Only the lead changes history.** The lead is a Claude session, so on your side no
   agent is the lead: every ChatGPT agent's git commit, merge, pull, push, rebase,
   cherry-pick, revert, reset, `am`, `commit-tree` or `update-ref` is blocked (roster A7).

Each guard must fail closed: if the check itself is missing or crashes, the action is
blocked, with a message telling the owner what to fix.

## What to do

1. **Say what your tooling can enforce,** from its own documentation or settings, not from
   memory: whether it runs a check before each action and can refuse it, what that check is
   given (the action, its working folder, which agent asked), and what sandbox or approval
   settings it has. If it cannot do one of the three, say so plainly, and propose the
   nearest thing that can be enforced.
2. **Set the guards up.** If your tooling can call a program before an action, you may call
   the same guard program, `xtask hook old-code`, `xtask hook gate-lock` or
   `xtask hook lead-only`. It reads the request as JSON on its input and exits 2 to block.
   It reads the fields `file_path`, `cwd`, `command` and `tool_name`, and treats a request
   with an `agent_id` or `agent_type` field as a subagent's. If your tooling sends
   different fields, say which, and propose how to bridge them. Do not change `xtask/`
   yourself; the lead will have it changed and tested.
3. **Try each guard through your real tools,** the way `GUARD_TRIALS.md` does. Every trial
   must name a file or folder that does not exist, and every command must only print text
   or read, so a guard that fails still reads nothing and changes nothing. For each guard,
   try at least one action it must block and one ordinary action it must let through. For
   the gate guard, create `target/gate.lock` in a throwaway copy of the repository, never in
   a worktree where a real gate may run, and delete it afterwards. Never read the old
   folders themselves to see whether the guard works.

## What to send back

One plain-text reply, which the owner will paste back to the lead:

- **Your tooling:** its name and version, and where the guards are set up (which file, or
  which setting).
- **For each guard:** how it is set up, the exact settings or text added, and a table of the
  trials, each with what was tried, what happened, and the message shown.
- **Gaps:** what your tooling cannot enforce, and what you propose instead.
- **Known limits:** ways round each guard that you found or suspect.

If you could not run something, say so and do not report what it would have shown (roster
rule A4). You change nothing in the repository but the settings of your own tooling. No
guard is called enforced on your side until the lead has checked your trials.
