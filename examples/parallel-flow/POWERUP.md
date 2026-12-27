# parallel-flow

Shows how a flow can run independent steps at the same time and join their
results. The design and build checks declare `needs: []`, so neither waits for
the other. The report step declares `needs: [design, build]`, so it starts only
after both checks finish.

## Run it

```sh
powerup run examples/parallel-flow
```

Expected output:

```text
design-ok
/build-ok
```

## Dependency rules

- A step without `needs` depends on the previous step. This keeps existing
  flows sequential.
- `needs: []` means no dependencies; the step is eligible to start immediately.
- `needs: [a, b]` waits for both named steps.
- Dependencies must refer to earlier steps, so a step can use their captured
  `steps.<id>.*` values.
- If a dependency fails and does not set `continue_on_error: true`, its
  dependents are marked skipped and the flow fails with the original exit code.
