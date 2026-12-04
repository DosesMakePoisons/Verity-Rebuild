# Guard trials

Roster section 7 says a guard is not called enforced until it has been tried through the
real tools of both model families. This file records each trial. Every trial named a file
or folder that does not exist, so a guard that failed would still have read nothing.

## Claude, 2026-12-03, second lead session (run inside this repository)

**First trial, guards as committed in af98824**

| Guard | Tried | Result |
|---|---|---|
| Old code | Read, Grep, Glob and a shell listing of full paths into four old folders, one in capitals | Blocked, reason shown |
| Old code | Fed to the guard program by hand: a relative path, a folder with no trailing slash, `cd` then a short path, `git -C`, Windows short names | All let through: **fault** |
| Edits during a gate | Edit of a file here while `target/gate.lock` existed | Blocked, reason shown |
| Edits during a gate | Write to a file outside this repository while the lock existed | Blocked: **fault** (rule B7 limits the guard to the worktree under test) |
| Edits during a gate | A shell command appending to a file while the lock existed | Let through: **fault**, not yet fixed; it waits on a ruling |
| Both | An ordinary read with the guard program missing | Let through with no notice: **fault** (the guards switched off silently) |
| Both | Ordinary reads and edits with no lock | Let through |

**Fixes.** A builder changed `xtask/src/hook.rs`, `xtask/src/main.rs` and
`.claude/settings.json`, and a case writer added the cases in `xtask/tests/cases/`.

- The old-code guard now finds a bare old folder name wherever no letter, digit, `-` or `_`
  comes just before it, after undoing JSON escapes.
- The edit guard now reads the edited file's path and blocks only when that file lies in a
  worktree whose gate is running, outside its `target/` folder.
- Both commands now find the program through `$CLAUDE_PROJECT_DIR`. They block, telling the
  owner to run `cargo build -p xtask` in a terminal, when the program is missing or crashes.

**Second trial, after the fixes**

| Guard | Tried | Result |
|---|---|---|
| Old code | A shell listing through a relative path into an old folder | Blocked |
| Old code | `git -C` pointed at an old folder, in mixed capitals | Blocked |
| Old code | An ordinary read here | Let through |
| Edits during a gate | Edit of a file here while the lock existed | Blocked, naming the worktree |
| Edits during a gate | Write to a file outside this repository while the lock existed | Let through |

**Shell commands during a gate.** The owner ruled on 2026-12-03 ("Yes, block them") that
while a gate runs, every shell command whose working folder is in the worktree under test is
blocked. A builder added it, and a case writer added `xtask/tests/cases/shell_cases.rs`.

**Third trial, during a real gate.** `cargo xtask gate deep` was started in the background
from this repository, so the gate took and released the lock itself.

| Guard | Tried | Result |
|---|---|---|
| Edits during a gate | A shell command here while the gate ran | Blocked: "shell commands there wait until it ends (guide B7)" |
| Edits during a gate | Edit of a file here while the gate ran | Blocked, naming the worktree |
| Edits during a gate | Write to a file outside this repository while the gate ran | Let through |
| Edits during a gate | A shell command here after the gate ended | Let through; the lock was gone |

This trial also shows the tooling reloaded the changed `.claude/settings.json` within the
session: the shell block exists only in the new settings.

**The third guard: only the lead changes history (roster A7).** Before building it, a
temporary hook that only saved each shell request showed what the tooling sends: a
subagent's request carries the fields `agent_id` and `agent_type`, and the lead's carries
neither. So a guard can tell them apart. A builder added `hook lead-only`: a subagent's shell
command is blocked when it names `git` and one of `commit`, `commit-tree`, `merge`, `pull`,
`push`, `rebase`, `cherry-pick`, `revert`, `am`, `reset` or `update-ref`, each as a whole
word. A case writer added `xtask/tests/cases/lead_cases.rs`.

The same work found that no guard watched the PowerShell tool, which the lead has. All three
guards now watch it.

**Fourth trial, 2026-12-03.** Every command only printed text, so none could change history
even if let through.

| Guard | Tried | Result |
|---|---|---|
| Lead only | Lead, shell: `echo git commit -m trial` | Let through |
| Lead only | Subagent, shell: the same | Blocked: "only the lead runs git commit, on the owner's word (roster A7)" |
| Lead only | Subagent, shell: `echo git log --oneline` | Let through |
| Lead only | Subagent, PowerShell: text naming `git push` | Blocked, naming `push` |
| Lead only | Subagent, PowerShell: `Write-Output "hello"` | Let through |
| Old code | Lead, PowerShell: a missing path ending in an old folder's name | Blocked |

The builder's and the case writer's own shell commands were also blocked once each, when
their text named git and commit. Both worked round it without a shell command naming them.

**Known limits, not fixed by reading text**

- A command that assembles an old folder's name at run time is not caught.
- A shell command run from another folder that changes this worktree by an absolute path is
  not caught while its gate runs.
- A subagent can still change history without naming git and a listed word in a shell
  command: by running a script file that does it, by assembling the words at run time, or by
  writing into the `.git` folder with the edit tools.
- A subagent's command that only reads, such as `git log --grep commit`, is blocked. That is
  accepted: no agent but the lead needs such a command.

**Not yet tried**

- The block when the guard program is missing has been tried by its command line in Git Bash
  only, not through the tooling, because renaming the program in a live session would lock
  that session out. Try it at the start of a fresh session.
- None of the guards has been tried through ChatGPT's tools.
