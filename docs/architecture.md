# Architecture

## Scope

A Rust starter that selects online devices for a limited software rollout batch. It only creates a plan and never connects to or updates devices.

## Design

The starter keeps domain logic in a small library and exposes a deterministic command-line example. Inputs and validation are explicit; no external service or credential is required.

## Production considerations

Before adapting this prototype for production, define persistence, authentication, observability, operational limits, threat model, and integration tests for the target environment.
