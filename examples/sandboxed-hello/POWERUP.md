# sandboxed-hello

Greets someone inside a capability-gated sandbox. This is the smallest executable
powerup that demonstrates explicit permissions:

- no network access;
- no writable paths;
- only the declared `echo` command may be executed.

## Run

```sh
powerup run examples/sandboxed-hello --input who=agent
```

The Linux backend uses Landlock and seccomp. On platforms without a sandbox backend,
`powerup run` stops with a clear error instead of silently running without protection.
`powerup validate` works on every platform.

## Permissions

```yaml
sandbox: true
permissions:
  network: false
  commands: [echo]
  files:
    read: []
    write: []
```
