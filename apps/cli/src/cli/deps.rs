use crate::ports::studio::StudioLauncher;

pub struct Deps {
    pub studio: Box<dyn StudioLauncher>,
}
