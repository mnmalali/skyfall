# Skyfall for Windows

## Ideal State

L3. I can install Skyfall and watch a spoken request become a completed Windows task.

L2. The Windows release owns the entire path from Start to a visible result.

- Recognizable purple Skyfall identity
- A target app selected before capture
- Real typing and button activation
- A downloadable installer verified by hash

L1. The installed launcher accepts a task and a target application, explains the scope of live control, and invokes the bundled Windows client and brain. A disposable target records the exact text and button activation. Dry run preserves target state. A release carries the tested installer.

## Vision

I can see what Skyfall changed in the app I selected and stop it while it works.

## Test strategy

| ID | Falsifying probe |
|---|---|
| Identity | Start menu or launcher displays upstream branding |
| Install | Fresh installation fails to launch the bundled runtime |
| Act | Target records different text or no button activation |
| Replay | A repeated planner activation causes a second press on the same unchanged button |
| Consent | Live input occurs before target selection and authorization |
| Voice | A spoken task fails to reach the installed input field |
| Release | Published download differs from the tested MSI |
