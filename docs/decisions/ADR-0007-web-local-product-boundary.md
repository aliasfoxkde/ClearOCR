# ADR-0007: Static Web Product and Optional Local Automation

**Status:** Proposed direction for product review  
**Date:** 2026-12-24  
**Context:** P12/P13 productivity workbench planning

## Context

ClearOCR's default distribution is a free static website with client-side Rust/WASM execution. It must not require SSR, a hosted database, account system or ClearOCR-operated document-processing service. At the same time, users who need recursive folder processing, output-path control, persistent indexing, scheduled tasks, API integration or MCP require operating-system capabilities that a browser cannot reliably provide.

Trying to force both modes into the same browser experience would either under-deliver automation or introduce a server dependency that conflicts with the product's privacy/cost model.

## Proposed decision

Treat ClearOCR as one shared Rust application with two deployment surfaces:

1. **ClearOCR Web:** static, client-side, zero-install and useful for bounded foreground document workflows. No document upload, default local-network calls, SSR or remote processing.
2. **ClearOCR Local:** optional installed desktop/headless tooling for filesystem integration, persistent local data, CLI, optional loopback API, MCP and explicitly configured automation.

Both surfaces consume the same Rust domain/application services and versioned contracts. TypeScript/WASM, Tauri, CLI, HTTP and MCP are adapters, not separate implementations.

Profiles should be versioned declarative data. The Web version may run supported bounded profiles in the active tab. Native Local execution may add recursive paths, watched folders and scheduling. Profiles must not embed arbitrary shell scripts.

No background service runs by default. Folder watch, scheduling, network binding, remote providers and persistent history are explicit user opt-ins.

## Consequences

### Positive

- The website remains cheap to host and useful without installation.
- Users retain a strong privacy-first workflow.
- Advanced automation has a clear home without weakening browser boundaries.
- One Rust application contract avoids behavior drift between GUI, CLI, API and MCP.
- Browser limitations are communicated honestly.

### Trade-offs

- Some features have different capability status on Web and Local.
- Desktop packaging and filesystem security require additional testing.
- Browser storage is quota-bound and cannot be promised as durable.
- A local API creates an attack surface and requires authentication, origin validation and loopback defaults.

## Security requirements

- No implicit localhost probing from the public static app.
- Local API is loopback-only by default and authenticated.
- Non-loopback binding requires separate explicit configuration and security review.
- Folder watches are disabled until configured with explicit input/output roots.
- Profile files cannot execute arbitrary scripts or escape allowed roots.
- Document bytes/text are never logged by default.

## Alternatives considered

### Add a hosted backend for automation

Rejected. It introduces service costs, document egress and accounts/operations that conflict with the default product promise.

### Implement all automation in browser

Rejected. Browser permissions do not provide reliable background folder watching, OS scheduling, arbitrary path writes or long-running headless jobs.

### Make desktop the primary product

Rejected as the default. It adds installation friction and weakens the free zero-install browser entry point.

## Implementation sequencing

- Finish P11 browser OCR productization first.
- Add profiles and bounded foreground workflows to Web.
- Reuse the same profile contract in the installed CLI.
- Add desktop, local API and MCP only against concrete use cases.
- Add folder watch/scheduling after the native job runner, storage and output policies are stable.

## References

- [Productivity workbench](../planning/PRODUCTIVITY_WORKBENCH.md)
- [Web/Local architecture](../planning/WEB_AND_LOCAL_AUTOMATION.md)
- [P12/P13 tasks](../tasks/P12-P13-productivity.md)
- [Current P11 release plan](../planning/RELEASE_PREPARATION_PLAN.md)
