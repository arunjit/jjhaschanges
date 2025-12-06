use jj_cli::cli_util::{CliRunner, CommandHelper};
use jj_cli::command_error::CommandError;
use jj_cli::ui::Ui;
use jj_lib::repo::Repo;

#[derive(clap::Parser, Clone, Debug)]
enum CustomCommand {
    HasChanges,
}

fn has_changes(ui: &mut Ui, command: &CommandHelper, _: CustomCommand) -> Result<(), CommandError> {
    let workspace_command = command.workspace_helper(ui)?;
    let repo = workspace_command.repo();
    let maybe_wc_commit = workspace_command
        .get_wc_commit_id()
        .map(|id| repo.store().get_commit(id))
        .transpose()?;
    if let Some(wc_commit) = &maybe_wc_commit {
        let parent_tree = wc_commit.parent_tree(repo.as_ref())?;
        let tree = wc_commit.tree();
        let wc_has_changes = tree.tree_ids() != parent_tree.tree_ids();
        if wc_has_changes {
            let mut formatter = ui.stdout_formatter();
            write!(formatter, "(±)")?;
        }
    }
    Ok(())
}

fn main() -> std::process::ExitCode {
    CliRunner::init().add_subcommand(has_changes).run().into()
}
