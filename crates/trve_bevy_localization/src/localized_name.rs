use bevy_app::{App, Plugin, PostUpdate};
use bevy_ecs::{
    component::Component,
    lifecycle::Insert,
    name::Name,
    observer::On,
    query::{Changed, QueryFilter, With},
    schedule::{
        IntoScheduleConfigs,
        common_conditions::{any_with_component, not, on_message},
    },
    system::Query,
};

use crate::prelude::{LocaleChanged, LocalizationManager};

pub(crate) struct LocalizedNamePlugin;

impl Plugin for LocalizedNamePlugin {
    fn build(&self, app: &mut App) {
        type Filter = (With<LocalizedName>, Changed<LocalizedName>);

        app.add_systems(
            PostUpdate,
            (
                update_localized_name::<()>.run_if(on_message::<LocaleChanged>),
                update_localized_name::<Filter>.run_if(not(on_message::<LocaleChanged>)),
            )
                .run_if(any_with_component::<LocalizedName>)
                .chain(),
        );
        app.add_observer(on_insert_localized_name);
    }
}

/// Localizes a [`Name`] component by synchronizing it
/// with a [`fluent_content::Request`] message.
#[derive(Component, Clone)]
#[require(Name)]
pub struct LocalizedName(pub String);

impl Default for LocalizedName {
    fn default() -> Self {
        LocalizedName::new("")
    }
}

impl LocalizedName {
    pub fn new(name: impl Into<String>) -> Self {
        Self(name.into())
    }
}

fn update_localized_name<F: QueryFilter>(
    mut q: Query<(&mut Name, &LocalizedName), F>,
    localization_manager: LocalizationManager,
) {
    for (mut name, localized_name) in &mut q {
        name.set(localization_manager.content(&localized_name.0));
    }
}

fn on_insert_localized_name(
    on: On<Insert<LocalizedName>>,
    mut q: Query<(&mut Name, &LocalizedName)>,
    localization_manager: LocalizationManager,
) {
    if let Ok((mut name, localized_name)) = q.get_mut(on.entity) {
        name.set(localization_manager.content(&localized_name.0));
    }
}
