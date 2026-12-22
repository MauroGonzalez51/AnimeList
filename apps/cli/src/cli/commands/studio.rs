use crate::cli::deps::Deps;

pub fn handle(deps: &Deps) -> anyhow::Result<()> {
    deps.studio.launch()
}
