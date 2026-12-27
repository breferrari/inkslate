---
name: next-task
description: Take the next ready inkslate task from Backlog.md (tools/backlog) and carry it to one pull request. Use in this repository when the user says "take next", "next task" or "keep going", or when no specific task is named. Also use it to start work that has no task yet, with a title. To build a whole feature phase by phase, use speckit-implement. Do not pick work from ROADMAP.md, which describes the phases and only points at tasks.
argument-hint: "A task id, or a title for work that has no task yet. Empty takes the next one"
---

# next-task

One task, one worktree, one pull request. The only exception is a test that fails until another task is built: it shares that task's pull request, so `main` stays working. Both tasks have the label `shared-pr`, and that task depends on the test: claim both together, on the branch of the test.

**This or `/speckit-implement`?** Use this for the one next ready task, of any feature or of none, such as a fix or a "Shape" task. It plans the task and waits for a yes. Use `/speckit-implement` to go through all the tasks of one feature, phase by phase, with its checklist gate. Both keep the tasks true in the same way, so one can go on where the other stopped.

1. **Clean up** what is merged: `tools/clean-up`. It removes the worktree and the local branch of each merged pull request. What it says with `you decide`, pass on, never force, and go on.
2. **Find it.** Start with `git fetch --prune`. With a task id, take that task, also when it has the label `waits`: whoever names it knows. If it is in To verify on `origin/main`, it is not built again and not claimed: you record what the try showed, on the branch of the work at hand or on a `tasks-` branch, and open the pull request. If it worked, use `tools/backlog task edit ink-N --append-notes "..." --check-ac <index> -s Done`. If it showed a fault, use `tools/backlog task edit ink-N --append-notes "..." -s "To Do"`, then `--clear-assignees`, and repeat that with the `--take-over` the tool prints. If its branch `ink-N` exists already, here or on the remote, you continue it. If the task is Done on `origin/main`, there is nothing to continue: do not push. Else work in its worktree, or make one with `git worktree add <folder> ink-N`, and skip the claim. Bring the branch up to date there with `git merge --ff-only origin/ink-N`, if it is on the remote. If that is refused, both sides have work: use `git merge origin/ink-N`. The task says where it stopped: an open question or an approval that is missing comes first, no plan means step 4, an open criterion step 5, and with every criterion ticked it is step 6. One with the label `shared-pr` is taken with its pair, on the branch of the test. With a title, look first whether a task for it exists, with `tools/backlog search "<words>" --type task --plain`, and take that one. A found task that is In Progress and not yours is somebody's work: say so and stop. If none does, the work has no task yet: go to step 3. With neither, list what can be taken, first things first:

   ```sh
   node -e '
   const run = c => require("child_process").execSync(c, { encoding: "utf8" })
   const tasks = JSON.parse(run("tools/backlog task list --json")).tasks
   const main = {}; let task = {}
   for (const line of run("git grep -hE \"^((id|status|updated_date|labels): |  - waits$)\" origin/main -- backlog").replace(/[\x27"]/g, "").split("\n")) {
     const [key, value] = line.split(": "); if (key === "id") task = main[value] = {}; else if (/\bwaits\b/.test(line)) task.waits = true; else task[key] ??= value
   }
   const phase = t => +(t.labels.find(l => /^phase-\d+$/.test(l)) ?? "phase-0").slice(6)
   const rank = t => phase(t) || (t.labels.includes("finding") ? -1 : 0)
   const found = tasks.filter(t => t.status === "To Do" && main[t.id] && main[t.id].updated_date == t.updatedAt && !t.needsFeedback && !t.labels.includes("waits") && !main[t.id].waits && t.dependencies.every(d => ["Done", "To verify"].includes(main[d]?.status)))
   const feature = t => t.milestone ?? t.id, order = [...new Set(found.map(feature))]
   found.sort((a, b) => order.indexOf(feature(a)) - order.indexOf(feature(b)) || rank(a) - rank(b))
   for (const t of found) console.log(t.id, t.title, t.labels.join(" "))'
   ```

   It has each To Do task on `origin/main` whose dependencies are all Done or in To verify on `origin/main`, without the ones that have an open question or the label `waits`. A task that another branch changed is left out until that branch is merged, and a dependency that is finished only on another branch does not count: your worktree does not have it yet. Within a feature, findings come first, then the phases. Take the first one. If none is left, say what blocks the rest and stop.
3. **Claim it.** Make a worktree beside this one on a branch named after the task: `git worktree add -b ink-N <folder> origin/main`. In it, set the task to In Progress and assign it to your login, with `-a @<login>`: `@me` would be saved as it is, and say nothing to others. Commit that and push the branch right away. If an edit is refused because another branch has different text, wait until the branch the tool names is merged. Then merge `origin/main` into yours, and keep one of each header line, as [`AGENTS.md`](../../../AGENTS.md#tasks) says. If the branch exists, the tool says the task is assigned, or the push is rejected, somebody else has it. If `tools/clean-up` named that branch with `you decide`, that is the reason instead: pass it on to the person. Either way, remove what you made and take the next one. That is for a task from the list: one you were given by id is continued, as step 2 says. For work that began with a title, only the id is taken: remove what you made and go back to step 2, which searches first. If the work is still new, the tool gives the task a free id. For work without a task, use `git worktree add --detach <folder> origin/main`, create the task there with its criteria, and `git switch -c ink-N` before you claim it. From a fork, open a draft pull request too.
4. **Plan.** Read the task, its spec, and the constitution. A task that begins with "Shape" ends in tasks, not in code: go through `/speckit-specify`, `/speckit-clarify` if something is open, and `/speckit-plan`. Wait for the maintainer's approval of the spec before the plan, and of the plan before `/speckit-tasks`. That step creates the feature's tasks and sets the "Shape" task Done, all in this one pull request. `/speckit-specify` always makes a new directory: a spec the task already refers to is context to read, never the directory to write. Your worktree is new, so Spec Kit does not know the feature there: name the new directory on each later step as `specs/NNN-name`, as [`AGENTS.md`](../../../AGENTS.md#name-the-feature) says. For any other, write a short plan in the task, show it, and **wait for a yes from the person you work for**. No answer is not a yes.
5. **Build, test first.** One failing test per criterion, failing for the right reason. Unit tests sit beside the code, tests of the public API in the crate's `tests/`, and the app's walks in `apps/dock/tests/`. Tick each criterion in the commit that meets it. Every commit that changes code passes the checks in step 6.
6. **Check.** Run the checks in [`AGENTS.md`](../../../AGENTS.md#rust-standards): the four host commands, and the app's three from `apps/dock/` if that folder changed. Read the change against the Rust standards there. For anything on screen, look at it in portrait and in landscape, and with keys alone and touch alone. Open every new reference screen before keeping it.
7. **Close.** Give each criterion its evidence, and set the task to Done when every criterion is met. It goes to To verify in the pull request that brings the last of what can be built, when the next move is the maintainer's: every open criterion is something they can try right now, or the writing down of what that try showed, and the task says what to try. Whoever records the result ticks those and sets it Done. Update the spec if behaviour changed, and any document the change made stale. All of it goes in the same pull request.
8. **Open the pull request** against `main`, assigned to `@me` if you have write access. Report what was checked and what was not. The maintainer merges. GitHub then removes the remote branch, and the next `tools/clean-up` the local one with its worktree.

## The emulator and the readers

A pass on a reader's real firmware in the emulator meets a criterion about how the app behaves. What only a panel or a hand can show, such as grays, ghosting, or how a swipe feels, stays an open criterion for the maintainer. A profile never becomes `hardware-verified` from an emulator run. [`apps/dock/README.md`](../../../apps/dock/README.md#run-it-without-a-reader) says how to run it.

## A question comes up

Put it in the task with `tools/backlog task ask`, commit and push that, and take another ready task. Say that the task is continued by its id, `/next-task ink-N`, once the question is answered. Answer it yourself only when the spec, the constitution, or a recorded decision (`tools/backlog decision list --plain`, and the earlier ones in [`docs/decisions.md`](../../../docs/decisions.md)) already does. `task ask` is for a question that holds up the work. A step that only the maintainer can do, such as a check on a reader, is not one: it stays an open criterion.

A choice between alternatives that the spec, the plan and the recorded decisions do not settle needs the maintainer's yes. Ask it on the task, and record the answer as a decision, as [`AGENTS.md`](../../../AGENTS.md#decisions) says. Name the decision on the task with `tools/backlog task edit ink-N --add-decision decision-N`.

## Stop and ask when

- the task contradicts the spec or a principle of the constitution
- the task is really two tasks
- something would be destroyed outside this branch
- you would post upstream, or write to a reader's card
- you conclude that something asked for should be dropped or narrowed

You may add. You may not subtract.
