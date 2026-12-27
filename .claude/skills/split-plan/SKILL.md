---
name: split-plan
description: Turn an approved plan (specs/NNN-name/plan.md) into Backlog.md tasks. Use after the maintainer approves a plan, or when asked to "split the plan". Replaces Spec Kit's tasks step.
---

# split-plan

1. **Check the plan is approved** and its constitution check passes. If the maintainer has not approved it, stop and ask.
2. **Look for tasks that exist:** `--search` does not look at references, so use this:

   ```sh
   tools/backlog task list --json | node -e 'for (const t of JSON.parse(require("fs").readFileSync(0)).tasks) if (t.references.some(r => r.includes("specs/NNN-name/"))) console.log(t.id, t.status, t.title)'
   ```

   Add what is missing, never a second copy. Then read `tools/backlog draft list --plain`: drafts are work waiting for its moment. If this plan brings that moment, `tools/backlog draft promote` it and make it wait on the right task.
3. **Cut it into tasks.** Each one is one pull request that leaves the host and the reader app working together: a reader with an older app must still be served. A task that touches a principle of the constitution names it in its criteria. What only a reader can show is a task of its own, or a criterion of its own, so that it holds up nothing else.
4. **Show the maintainer the list** (title, criteria, what waits on what) and wait for their yes.
5. **Create them** in order, each with:

   ```sh
   tools/backlog task create "Add ..." -d "why, and what is not obvious" \
     --ac "something a test or a person can check" --dep ink-N \
     --ref specs/NNN-name/spec.md
   ```

6. **Write `specs/NNN-name/tasks.md`:** the ids of the feature's tasks with their titles, in the order they are to be built, one a line. Principle V of the constitution asks for this file before the work starts. It holds no state and no detail: those are in the backlog.
7. **Check:** `tools/backlog task list --ready --plain` shows only tasks that can start now, and every requirement in the spec is covered by a task. Name any that is not.
