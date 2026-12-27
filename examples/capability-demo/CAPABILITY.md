# capability-demo

This capability proves the runtime loop without pretending to be a product
workflow.

## When to use it

Use it when you are developing or demonstrating the capability runtime:

- the `record` tool runs a real command and captures stdout;
- the `implement` step pauses the run for an agent;
- `capability resume` attaches the agent's artifacts;
- the evidence gate records the required steps and the change patch.

## Failure modes

- Running in a directory that is not a git repository returns a clear error.
- Resuming without `--artifacts` keeps the run waiting.
- A failing tool marks the run failed and cannot produce passing evidence.

## Next step

Replace `record` with a real repository tool and `implementation` with a
concrete agent handoff contract.
