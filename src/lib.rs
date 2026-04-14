use std::{fs, str::FromStr};
use zed_extension_api::{self as zed, LanguageServerId, Result, serde_json, settings::LspSettings};

struct ZeusExtension {
    cached_binary_path: Option<String>,
}

#[derive(Clone)]
struct AlsBinary {
    path: String,
    args: Option<Vec<String>>,
    environment: Option<Vec<(String, String)>>,
}

impl ZeusExtension {
    fn language_server_binary(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<AlsBinary> {
        let mut args: Option<Vec<String>> = None;
        let (platform, arch) = zed::current_platform();
        let environment = match platform {
            zed::Os::Mac | zed::Os::Linux => Some(worktree.shell_env()),
            zed::Os::Windows => None,
        };
        let mut tmpArgs = Vec::new();
        tmpArgs.push(String::from_str("--stdlib").unwrap());
        tmpArgs.push(String::from_str("/home/stefan/projects/zeus-lang/stdlib").unwrap());
        args = Some(tmpArgs);
        if let Ok(lsp_settings) = LspSettings::for_worktree("zeus", worktree) {
            if let Some(binary) = lsp_settings.binary {
                args = binary.arguments;
                if let Some(path) = binary.path {
                    return Ok(AlsBinary {
                        path: path.clone(),
                        args,
                        environment,
                    });
                }
            }
        }

        if let Some(path) = worktree.which("zeus") {
            return Ok(AlsBinary {
                path,
                args,
                environment,
            });
        }

        if let Some(path) = &self.cached_binary_path {
            if fs::metadata(path).map_or(false, |stat| stat.is_file()) {
                return Ok(AlsBinary {
                    path: path.clone(),
                    args,
                    environment,
                });
            }
        }

        zed::set_language_server_installation_status(
            language_server_id,
            &zed::LanguageServerInstallationStatus::CheckingForUpdate,
        );

        // let release =
        //     zed::latest_github_release("AdaCore/ada_language_server", zed::GithubReleaseOptions {
        //         require_assets: true,
        //         pre_release: false,
        //     })?;
        // let arch: &str = match arch {
        //     zed::Architecture::Aarch64 => "arm64",
        //     zed::Architecture::X86 => "x86",
        //     zed::Architecture::X8664 => "x64",
        // };
        // let os: &str = match platform {
        //     zed::Os::Mac => "darwin",
        //     zed::Os::Linux => "linux",
        //     zed::Os::Windows => "win32",
        // };
        //let asset_name: String = format!("als-{}-{}-{}.tar.gz", release.version, os, arch);

        // let version_dir = format!("als-{}", release.version);
        // let binary_path_prefix = format!("integration/vscode/ada/{arch}/{os}");
        let binary_path = match platform {
            zed::Os::Mac | zed::Os::Linux => {
                format!("/home/stefan/projects/zeus-lang/cmake-build-debug/zeus-lsp/zeusls")
            }
            zed::Os::Windows => {
                String::new() //format!("{version_dir}/{binary_path_prefix}/zeusls.exe")
            }
        };

        if !fs::metadata(&binary_path).map_or(false, |stat| stat.is_file()) {
            zed::set_language_server_installation_status(
                language_server_id,
                &zed::LanguageServerInstallationStatus::Failed(
                    String::from_str("language server path is not valid").unwrap(),
                ),
            );

            // zed::download_file(
            //     &download_url,
            //     &version_dir,
            //     zed::DownloadedFileType::GzipTar,
            // )
            // .map_err(|e| format!("failed to download file: {e}"))?;

            // zed::make_file_executable(&binary_path)?;

            // let entries =
            //     fs::read_dir(".").map_err(|e| format!("failed to list working directory {e}"))?;
            // for entry in entries {
            //     let entry = entry.map_err(|e| format!("failed to load directory entry {e}"))?;
            //     if entry.file_name().to_str() != Some(&version_dir) {
            //         fs::remove_dir_all(entry.path()).ok();
            //     }
            // }
        }

        self.cached_binary_path = Some(binary_path.clone());
        Ok(AlsBinary {
            path: binary_path,
            args,
            environment,
        })
    }
}

impl zed::Extension for ZeusExtension {
    fn new() -> Self {
        Self {
            cached_binary_path: None,
        }
    }

    fn language_server_command(
        &mut self,
        language_server_id: &LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<zed::Command> {
        let als_binary = self.language_server_binary(language_server_id, worktree)?;
        Ok(zed::Command {
            command: als_binary.path,
            args: als_binary.args.unwrap_or_default(),
            env: als_binary.environment.unwrap_or_default(),
        })
    }

    fn language_server_workspace_configuration(
        &mut self,
        _language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> Result<Option<serde_json::Value>> {
        let settings = LspSettings::for_worktree("zeus", worktree)
            .ok()
            .and_then(|lsp_settings| lsp_settings.settings.clone())
            .unwrap_or_default();
        Ok(Some(settings))
    }
}

zed::register_extension!(ZeusExtension);
