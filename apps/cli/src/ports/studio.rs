pub trait StudioLauncher {
    fn launch(&self) -> anyhow::Result<()>;
}
