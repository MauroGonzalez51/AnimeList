use crate::ports::studio::StudioLauncher;

#[cfg(feature = "studio")]
pub struct InProcessStudio;

#[cfg(feature = "studio")]
impl StudioLauncher for InProcessStudio {
    fn launch(&self) -> anyhow::Result<()> {
        app_lib::run()
    }
}

#[cfg(feature = "studio")]
pub fn production_studio() -> Box<dyn StudioLauncher> {
    Box::new(InProcessStudio)
}

#[cfg(not(feature = "studio"))]
pub struct DisabledStudio;

#[cfg(not(feature = "studio"))]
impl StudioLauncher for DisabledStudio {
    fn launch(&self) -> anyhow::Result<()> {
        anyhow::bail!("this build does not include studio (feature `studio`)")
    }
}

#[cfg(not(feature = "studio"))]
pub fn production_studio() -> Box<dyn StudioLauncher> {
    Box::new(DisabledStudio)
}
