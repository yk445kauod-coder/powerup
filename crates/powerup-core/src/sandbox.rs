//! Capability-gated execution.
//!
//! Powerups declare the network, filesystem and command capabilities they need.
//! When sandboxing is enabled this module enforces those declarations on Linux
//! with Landlock (filesystem and executable access) and seccomp (network).
//! Other platforms reject sandboxed runs with a clear error instead of silently
//! running without protection.

use std::path::PathBuf;

use tokio::process::Command;

use crate::error::Result;
use crate::model::Permissions;
use crate::validate::LoadedPowerup;

/// A prepared policy, used by the runner and by tests.
#[derive(Debug, Clone)]
pub struct SandboxPolicy {
    pub root: PathBuf,
    pub cwd: Option<PathBuf>,
    pub permissions: Permissions,
    pub program: String,
}

impl SandboxPolicy {
    pub fn new(
        powerup: &LoadedPowerup,
        permissions: &Permissions,
        program: &str,
        cwd: Option<PathBuf>,
    ) -> Self {
        Self {
            root: powerup.root().to_path_buf(),
            cwd,
            permissions: permissions.clone(),
            program: program.to_owned(),
        }
    }
}

/// Returns a human-readable backend name.
pub fn backend() -> &'static str {
    #[cfg(target_os = "linux")]
    {
        "linux-landlock+seccomp"
    }
    #[cfg(not(target_os = "linux"))]
    {
        "unsupported"
    }
}

/// Applies a prepared sandbox to a child command.
pub fn apply(command: &mut Command, policy: &SandboxPolicy) -> Result<()> {
    #[cfg(target_os = "linux")]
    {
        linux::apply(command, policy)
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = (command, policy);
        Err(crate::error::Error::SandboxUnsupported {
            reason: "this build has no sandbox backend; use Linux 6.7+ or run without --sandbox"
                .to_owned(),
        })
    }
}

#[cfg(target_os = "linux")]
mod linux {
    use std::io;
    use std::os::unix::process::CommandExt;
    use std::path::{Path, PathBuf};

    use landlock::{
        ABI, Access, AccessFs, AccessNet, BitFlags, CompatLevel, Compatible, PathBeneath, PathFd,
        Ruleset, RulesetAttr, RulesetCreated, RulesetCreatedAttr,
    };
    use seccompiler::{BpfProgram, SeccompAction, SeccompFilter, TargetArch};
    use tokio::process::Command;

    use crate::error::{Error, Result};

    use super::SandboxPolicy;

    const ABI: ABI = ABI::V4;

    pub fn apply(command: &mut Command, policy: &SandboxPolicy) -> Result<()> {
        let rules = prepare_rules(policy)?;
        let filter = if policy.permissions.network {
            None
        } else {
            Some(network_filter()?)
        };

        // SAFETY: this runs between fork and exec. The ruleset and filter were
        // allocated and validated in the parent; the closure only performs
        // kernel syscalls and returns an error without running user code.
        #[allow(unsafe_code)]
        unsafe {
            command.as_std_mut().pre_exec(move || {
                rules
                    .try_clone()
                    .map_err(|source| io::Error::other(format!("clone sandbox rules: {source}")))?
                    .restrict_self()
                    .map_err(|source| io::Error::other(format!("apply landlock: {source}")))?;
                if let Some(filter) = &filter {
                    seccompiler::apply_filter(filter)
                        .map_err(|source| io::Error::other(format!("apply seccomp: {source}")))?;
                }
                Ok(())
            });
        }
        Ok(())
    }

    fn prepare_rules(policy: &SandboxPolicy) -> Result<RulesetCreated> {
        let permissions = &policy.permissions;
        let ruleset = Ruleset::default()
            .set_compatibility(CompatLevel::HardRequirement)
            .handle_access(AccessFs::from_all(ABI))
            .map_err(|source| Error::Sandbox {
                reason: format!("cannot enable filesystem sandboxing: {source}"),
            })?;
        let ruleset = if permissions.network {
            ruleset
        } else {
            ruleset
                .handle_access(AccessNet::BindTcp | AccessNet::ConnectTcp)
                .map_err(|source| Error::Sandbox {
                    reason: format!("cannot enable network sandboxing: {source}"),
                })?
        };
        let mut rules = ruleset.create().map_err(|source| Error::Sandbox {
            reason: format!("cannot create sandbox ruleset: {source}"),
        })?;

        let read_access = AccessFs::from_read(ABI) & !AccessFs::Execute;
        for path in system_read_paths() {
            rules = add_rule(rules, &path, read_access)?;
        }
        rules = add_rule(rules, &policy.root, read_access)?;
        if let Some(cwd) = &policy.cwd {
            rules = add_rule(rules, cwd, read_access)?;
        }

        for path in &permissions.files.read {
            let path = resolve(&policy.root, path)?;
            rules = add_rule(rules, &path, read_access)?;
        }
        let write_access = AccessFs::from_all(ABI) & !AccessFs::Execute;
        for path in &permissions.files.write {
            let path = resolve_write(&policy.root, path)?;
            rules = add_rule(rules, &path, write_access)?;
        }

        let execute_access = AccessFs::Execute | AccessFs::ReadFile;
        for path in loader_paths() {
            rules = add_rule(rules, &path, execute_access)?;
        }
        let command_paths = command_paths(&policy.root, &policy.program, &permissions.commands)?;
        for path in command_paths {
            rules = add_rule(rules, &path, execute_access)?;
        }
        Ok(rules)
    }

    fn add_rule(
        rules: RulesetCreated,
        path: &Path,
        access: BitFlags<AccessFs>,
    ) -> Result<RulesetCreated> {
        if !path.exists() {
            return Ok(rules);
        }
        let access = if path.is_dir() {
            access
        } else {
            access & AccessFs::from_file(ABI)
        };
        let fd = PathFd::new(path).map_err(|source| Error::Sandbox {
            reason: format!("cannot open `{}` for Landlock: {source}", path.display()),
        })?;
        rules
            .add_rule(PathBeneath::new(fd, access))
            .map_err(|source| Error::Sandbox {
                reason: format!(
                    "cannot add Landlock rule for `{}`: {source}",
                    path.display()
                ),
            })
    }

    fn loader_paths() -> Vec<PathBuf> {
        [
            "/lib64/ld-linux-x86-64.so.2",
            "/lib/x86_64-linux-gnu/ld-linux-x86-64.so.2",
            "/lib/ld-linux.so.2",
            "/lib64/ld-linux-aarch64.so.1",
            "/lib/aarch64-linux-gnu/ld-linux-aarch64.so.1",
            "/lib/ld-musl-x86_64.so.1",
            "/lib/ld-musl-aarch64.so.1",
        ]
        .into_iter()
        .map(PathBuf::from)
        .filter(|path| path.exists())
        .collect()
    }

    fn system_read_paths() -> Vec<PathBuf> {
        [
            "/usr", "/bin", "/sbin", "/lib", "/lib64", "/etc", "/proc", "/sys",
        ]
        .into_iter()
        .map(PathBuf::from)
        .filter(|path| path.exists())
        .chain(
            [
                "/dev/null",
                "/dev/zero",
                "/dev/full",
                "/dev/urandom",
                "/dev/random",
            ]
            .into_iter()
            .map(PathBuf::from)
            .filter(|path| path.exists()),
        )
        .collect()
    }

    fn resolve(root: &Path, path: &Path) -> Result<PathBuf> {
        let joined = if path.is_absolute() {
            path.to_path_buf()
        } else {
            root.join(path)
        };
        joined.canonicalize().map_err(|source| Error::Sandbox {
            reason: format!(
                "cannot resolve sandbox path `{}`: {source}",
                joined.display()
            ),
        })
    }

    fn resolve_write(root: &Path, path: &Path) -> Result<PathBuf> {
        let joined = if path.is_absolute() {
            path.to_path_buf()
        } else {
            root.join(path)
        };
        match joined.canonicalize() {
            Ok(path) => Ok(path),
            Err(source) if source.kind() == io::ErrorKind::NotFound => {
                let mut ancestor = joined.parent();
                while let Some(path) = ancestor {
                    if path.exists() {
                        return path.canonicalize().map_err(|source| Error::Sandbox {
                            reason: format!(
                                "cannot resolve sandbox path `{}`: {source}",
                                path.display()
                            ),
                        });
                    }
                    ancestor = path.parent();
                }
                Err(Error::Sandbox {
                    reason: format!(
                        "cannot resolve sandbox path `{}`: no existing parent directory",
                        joined.display()
                    ),
                })
            }
            Err(source) => Err(Error::Sandbox {
                reason: format!(
                    "cannot resolve sandbox path `{}`: {source}",
                    joined.display()
                ),
            }),
        }
    }

    fn command_paths(root: &Path, program: &str, commands: &[String]) -> Result<Vec<PathBuf>> {
        let mut allowed: Vec<String> = commands.to_vec();
        if allowed.is_empty() {
            allowed.push(program.to_owned());
        }
        if allowed.iter().any(|command| command == "*") {
            return Ok(["/usr", "/bin", "/sbin", "/lib", "/lib64"]
                .into_iter()
                .map(PathBuf::from)
                .filter(|path| path.exists())
                .collect());
        }
        let mut paths = Vec::new();
        for command in allowed {
            if command.trim().is_empty() {
                continue;
            }
            let candidate = Path::new(&command);
            let resolved = if candidate.is_absolute() || candidate.components().count() > 1 {
                let path = if candidate.is_absolute() {
                    candidate.to_path_buf()
                } else {
                    root.join(candidate)
                };
                path.canonicalize().map_err(|source| Error::Sandbox {
                    reason: format!("cannot resolve command `{command}`: {source}"),
                })?
            } else {
                resolve_in_path(&command).ok_or_else(|| Error::Sandbox {
                    reason: format!("command `{command}` was not found on PATH"),
                })?
            };
            paths.push(resolved);
        }
        Ok(paths)
    }

    fn resolve_in_path(command: &str) -> Option<PathBuf> {
        let path = std::env::var_os("PATH")?;
        for directory in std::env::split_paths(&path) {
            let candidate = directory.join(command);
            if candidate.is_file() {
                return candidate.canonicalize().ok();
            }
        }
        None
    }

    fn network_filter() -> Result<BpfProgram> {
        let syscalls = [
            libc::SYS_socket,
            libc::SYS_socketpair,
            libc::SYS_connect,
            libc::SYS_bind,
            libc::SYS_listen,
            libc::SYS_accept,
            libc::SYS_accept4,
            libc::SYS_sendto,
            libc::SYS_sendmsg,
            libc::SYS_recvfrom,
            libc::SYS_recvmsg,
            libc::SYS_setsockopt,
            libc::SYS_getsockopt,
            libc::SYS_getsockname,
            libc::SYS_getpeername,
            libc::SYS_shutdown,
        ];
        let rules = syscalls
            .into_iter()
            .map(|syscall| (syscall, Vec::new()))
            .collect();
        let filter = SeccompFilter::new(
            rules,
            SeccompAction::Allow,
            SeccompAction::Errno(libc::EPERM as u32),
            target_arch()?,
        )
        .map_err(|source| Error::Sandbox {
            reason: format!("cannot build network filter: {source}"),
        })?;
        filter.try_into().map_err(|source| Error::Sandbox {
            reason: format!("cannot compile network filter: {source}"),
        })
    }

    fn target_arch() -> Result<TargetArch> {
        #[cfg(target_arch = "x86_64")]
        {
            Ok(TargetArch::x86_64)
        }
        #[cfg(target_arch = "aarch64")]
        {
            Ok(TargetArch::aarch64)
        }
        #[cfg(target_arch = "riscv64")]
        {
            Ok(TargetArch::riscv64)
        }
        #[cfg(not(any(
            target_arch = "x86_64",
            target_arch = "aarch64",
            target_arch = "riscv64"
        )))]
        {
            Err(crate::error::Error::SandboxUnsupported {
                reason: "seccomp filtering is not supported on this Linux architecture".to_owned(),
            })
        }
    }
}
