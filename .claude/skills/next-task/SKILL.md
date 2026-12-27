---
name: next-task
description: Take the next ready inkslate task from Backlog.md (tools/backlog) and carry it to one pull request. Use in this repository when the user says "take next", "next task" or "keep going", or when no specific task is named. To build a whole feature phase by phase, use speckit-implement. Do not pick work from ROADMAP.md, which describes the phases and only points at tasks.
---

# next-task

One task, one worktree, one pull request.

**This or `/speckit-implement`?** Use this for the one next ready task, of any feature or of none, such as a fix or a "Shape" task. It plans the task and waits for a yes. Use `/speckit-implement` to go through all the tasks of one feature, phase by phase, with its checklist gate. Both keep the tasks true in the same way, so one can go on where the other stopped.

1. **Clean up** what an earlier session left: `tools/clean-up`. It removes the worktree and local branch of each merged pull request. Pass on every line that says `you decide`, and go on.
2. **Find it.** `git fetch`, then list the candidates:

   ```sh
   node -e '
   const run = c => require("child_process").execSync(c, { encoding: "utf8" })
   const list = f => JSON.parse(run("tools/backlog task list --json" + f)).tasks
   const tasks = list(""), main = run("git ls-tree -r --name-only origin/main backlog/tasks")
   const met = new Set([...list(" --completed"), ...tasks.filter(t => ["Done", "To verify"].includes(t.status))].map(t => t.id))
   for (const t of tasks) if (t.status === "To Do" && !t.needsFeedback && t.dependencies.every(d => met.has(d)))
     console.log(t.id, main.includes("/" + t.id.toLowerCase() + " - ") ? "" : "(not on main)", t.title)'
   ```

   It is the ready list, plus the tasks whose unfinished dependencies are all in To verify: for taking work, those count as met. It leaves out tasks with an open question. Go through it from the top:
   - A task that is `(not on main)` cannot be claimed yet. Pass over it, and name the branch it is on: `git log --all --source -1 --format=%S -- 'backlog/tasks/ink-N - *'`.
   - The list has no descriptions. Read each candidate with `tools/backlog task view ink-N --plain` before you take it. Pass over one whose description starts with `Waits for`, unless what it waits for is there now.

   Take the first that is left. If none is, say what blocks the rest and stop.
3. **Claim it.** Make a worktree beside this one from `origin/main`. In it, set the task to In Progress and assign it. Commit that and push the branch right away, so others see it is taken. From a fork, open a draft pull request too.
4. **Plan.** Read the task, its spec, and the constitution. A task that begins with "Shape" ends in tasks, not in code: go through `/speckit-specify`, `/speckit-clarify` if something is open, and `/speckit-plan`. Wait for the maintainer's approval of the spec before the plan, and of the plan before `/speckit-tasks`. That step creates the feature's tasks and sets the "Shape" task Done, all in this one pull request. `/speckit-specify` always makes a new directory: a spec the task already refers to is context to read, never the directory to write. Your worktree is new, so Spec Kit does not know the feature there: name the new directory on each later step as `specs/NNN-name`, as [`AGENTS.md`](../../../AGENTS.md#name-the-feature) says. For any other, write a short plan in the task, show it, and **wait for a yes from the person you work for**. No answer is not a yes.
5. **Build, test first.** One failing test per criterion, failing for the right reason. Unit tests sit beside the code, tests of the public API in the crate's `tests/`, and the app's walks in `apps/dock/tests/`. Tick each criterion in the commit that meets it.
6. **Check.** Run the checks in [`AGENTS.md`](../../../AGENTS.md#rust-standards): the four host commands, and the app's three from `apps/dock/` if that folder changed. Read the change against the Rust standards there. For anything on screen, look at it in portrait and in landscape, and with keys alone and touch alone. Open every new reference screen before keeping it.
7. **Close.** Give each criterion its evidence, and set the task to Done when every criterion is met. It goes to To verify when all that can be built is merged and the next move is the maintainer's: every open criterion is something they can try right now, or the writing down of what that try showed, and the task says what to try. Whoever records the result ticks those and sets it Done. Update the spec if behaviour changed, and any document the change made stale. All of it goes in the same pull request.
8. **Open the pull request** against `main`, assigned to `@me` if you have write access. Read the task once more: a pull request is not ready while a task it touches says something else than the work. Report what was checked and what was not. The maintainer merges.
9. **Clean up once it is merged.** From another worktree with the current `main`, run `tools/clean-up`. If it says `you decide`, ask the person you work for: never force it. It leaves the remote branch, and so does GitHub in this repository. Delete your own there.

## The emulator and the readers

A pass on a reader's real firmware in the emulator meets a criterion about how the app behaves. What only a panel or a hand can show, such as grays, ghosting, or how a swipe feels, stays an open criterion for the maintainer. A profile never becomes `hardware-verified` from an emulator run. [`apps/dock/README.md`](../../../apps/dock/README.md#run-it-without-a-reader) says how to run it.

## A question comes up

Put it in the task with `tools/backlog task ask` and take another ready task. Answer it yourself only when the spec, the constitution, or a recorded decision (`tools/backlog decision list --plain`, and the earlier ones in [`docs/decisions.md`](../../../docs/decisions.md)) already does. `task ask` is for a question that holds up the work. A step that only the maintainer can do, such as a check on a reader, is not one: it stays an open criterion.

A choice between alternatives that the spec, the plan and the recorded decisions do not settle needs the maintainer's yes. Ask it on the task, and record the answer as a decision, as [`AGENTS.md`](../../../AGENTS.md#decisions) says. Name the decision on the task with `tools/backlog task edit ink-N --add-decision decision-N`.

## Stop and ask when

- the task contradicts the spec or a principle of the constitution
- the task is really two tasks
- something would be destroyed outside this branch
- you would post upstream, or write to a reader's card
- you conclude that something asked for should be dropped or narrowed

You may add. You may not subtract.
