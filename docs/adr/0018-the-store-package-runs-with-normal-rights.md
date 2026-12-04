# 0018 - The Store package runs with normal rights

- **Status**: accepted; supersedes 0017 decision 5 in part
- **Date**: 2026-12-04

## Context

ADR-0017 had the Store package declare the restricted capability `allowElevation`, so its "Run as administrator" setting could work as it does in the zip. Microsoft Store certification refused the capability (policy 10.6.3) and asked either to remove it or to ask again with a longer justification.

The setting exists because Windows keeps a program with normal rights away from windows that run as administrator: a `CuaKey` with normal rights neither sees the keys typed there nor can send keys to them, so Vietnamese typing stays off in those windows only. Few people type Vietnamese in such windows (an administrator terminal, Registry Editor, installers); the exceptions are some games and business programs that users run as administrator. Other Vietnamese input methods share the limit: UniKey runs with normal rights unless the user starts it as administrator, and OpenKey has the same setting as `CuaKey`.

A second request would have to show that no less privileged way exists, and one does: a text service (TSF) runs inside each program, administrator ones included, with no elevation. That is a different design from the keyboard hook, so another request would likely be refused.

## Decision

1. **The Store package does not declare `allowElevation`.** `services/cuakey/desktop/package/AppxManifest.xml` declares `runFullTrust` only.
2. **The Store install never runs as administrator.** When the app runs from its package (`Install::Packaged`), the "Run as administrator" setting counts as off: it never restarts itself elevated, it starts with Windows through the package's startup task alone, and a change to that setting changes nothing in Windows. A setting left on by the zip install is ignored the same way.
3. **The Store install's settings window does not show the setting** (`Platform::WindowsStore`).
4. **The zip install keeps the setting** and behaves as before.
5. This replaces, in ADR-0017 decision 5, the bullets "starting elevated keeps the scheduled task" and "the manifest declares the restricted capability `allowElevation`". Its other bullets stand.

## Consequences

- Positive: the package asks for no capability the Store refused, so certification no longer stops on it. The Store build never shows an option that would fail.
- Negative: a Store user cannot type Vietnamese in windows that run as administrator; they need the zip build for that. A user who moves from the zip to the Store with the elevated startup task still in place gets a notice at start that changing it needs administrator rights, until they delete the task in Task Scheduler.
- Neutral: the tests cover which rights each install asks for, not what Windows does with the package; that is still checked by registering it by hand.

## Alternatives considered

- **Ask again with a longer justification**: keeps the setting for Store users, but the text service alternative answers the question Microsoft asks, so a refusal is likely, and each try waits on certification.
- **A text service (TSF) instead of the keyboard hook**: types in every window without elevation, as Windows' own Vietnamese keyboards do, but it is a different engine host and far larger than this change.
- **`uiAccess`**: lets a signed program in a protected folder reach administrator windows without elevation, but it is meant for accessibility tools, whether a Store package may use it is not known here, and asking would be another request of the same kind.
- **Keep the setting visible in the Store build**: it would only ever fail with "Could not restart CuaKey as administrator".
