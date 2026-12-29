use zed_extension_api as zed;

struct LoveCExtension;

impl zed::Extension for LoveCExtension {
    fn new() -> Self {
        Self
    }

    fn language_server_command(
        &mut self,
        _language_server_id: &zed::LanguageServerId,
        worktree: &zed::Worktree,
    ) -> zed::Result<zed::Command> {
        let settings =
            zed::settings::LspSettings::for_worktree(
                "lovec-language-server",
                worktree,
            )?;

        let binary_settings = settings.binary;

        let command = binary_settings
            .as_ref()
            .and_then(|binary| binary.path.clone())
            .or_else(|| worktree.which("lovec-lsp"))
            .ok_or_else(|| {
                "LoveC LSP not found. Set lsp.lovec-language-server.binary.path in Zed settings.".to_string()
            })?;

        let args = binary_settings
            .as_ref()
            .and_then(|binary| binary.arguments.clone())
            .unwrap_or_default();

        let env = binary_settings
            .and_then(|binary| binary.env)
            .unwrap_or_default()
            .into_iter()
            .collect();

        Ok(zed::Command {
            command,
            args,
            env,
        })
    }
}

zed::register_extension!(LoveCExtension);
