//! Crafting menu filtering, recipe availability summaries, and desktop Bevy overlay.

use crate::gameplay::crafting::{all_recipes, can_craft, CraftingStation, Recipe, RecipeCategory};
use crate::player::inventory::Inventory;

pub fn filtered_recipes(category: Option<RecipeCategory>) -> Vec<&'static Recipe> {
    all_recipes()
        .iter()
        .filter(|r| category.map(|c| r.category == c).unwrap_or(true))
        .collect()
}

pub fn describe_recipe(
    recipe: &Recipe,
    inv: &Inventory,
    stations: &[CraftingStation],
    creative: bool,
) -> (String, bool) {
    let craftable = can_craft(recipe, inv, stations, creative);
    let ing: Vec<String> = recipe
        .ingredients
        .iter()
        .map(|&(item, count)| format!("{} {}/{}", item.def().name, inv.count_item(item), count))
        .collect();
    let label = format!(
        "{} x{} [{}] — {}",
        recipe.name,
        recipe.output.1,
        recipe.station.label(),
        ing.join(", ")
    );
    (label, craftable)
}

#[cfg(feature = "desktop")]
pub mod desktop_ui {
    use bevy::picking::hover::Hovered;
    use bevy::prelude::*;
    use bevy::ui_widgets::{Activate, Button};

    use crate::game::{AppScreen, WildreachSession};
    use crate::gameplay::crafting::{all_recipes, craft_instant};
    use crate::save::world_save::GameMode;
    use crate::ui::crafting_menu::describe_recipe;

    #[derive(Component)]
    pub struct CraftingRoot;

    pub fn spawn_crafting_ui(mut commands: Commands, session: Res<WildreachSession>) {
        let stations = session.building.nearby_stations(session.player.position, 8.0);
        let creative = matches!(session.game_mode, GameMode::Creative);

        let root = commands
            .spawn((
                CraftingRoot,
                Node {
                    width: Val::Percent(100.0),
                    height: Val::Percent(100.0),
                    flex_direction: FlexDirection::Column,
                    padding: UiRect::all(Val::Px(42.0)),
                    row_gap: Val::Px(10.0),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.05, 0.07, 0.09, 0.90)),
            ))
            .id();

        let title = commands
            .spawn((
                Text::new("CRAFTING, COOKING & SMELTING"),
                TextFont { font_size: FontSize::Px(26.0), ..default() },
                TextColor(Color::WHITE),
            ))
            .id();
        commands.entity(root).add_child(title);

        let list = commands
            .spawn(Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(4.0),
                width: Val::Px(760.0),
                overflow: Overflow::scroll_y(),
                ..default()
            })
            .id();
        commands.entity(root).add_child(list);

        for recipe in all_recipes().iter().take(28) {
            let (label, craftable) = describe_recipe(recipe, &session.inventory, &stations, creative);
            let rid = recipe.id;
            let color = if craftable {
                Color::srgba(0.18, 0.44, 0.28, 0.92)
            } else {
                Color::srgba(0.16, 0.18, 0.20, 0.72)
            };
            let btn = commands
                .spawn((
                    Button,
                    Hovered::default(),
                    Node {
                        width: Val::Percent(100.0),
                        padding: UiRect::axes(Val::Px(12.0), Val::Px(6.0)),
                        ..default()
                    },
                    BackgroundColor(color),
                    children![(
                        Text::new(label),
                        TextFont { font_size: FontSize::Px(14.0), ..default() },
                        TextColor(if craftable { Color::WHITE } else { Color::srgb(0.65, 0.65, 0.65) }),
                    )],
                ))
                .observe(move |_: On<Activate>, mut s: ResMut<WildreachSession>| {
                    let stations_now = s.building.nearby_stations(s.player.position, 8.0);
                    let is_creative = matches!(s.game_mode, GameMode::Creative);
                    if let Some(r) = all_recipes().iter().find(|r| r.id == rid) {
                        match craft_instant(r, &mut s.inventory, &stations_now, is_creative) {
                            Ok((item, qty)) => {
                                s.set_notice(format!("Crafted {} x{}", item.def().name, qty));
                            }
                            Err(msg) => s.set_notice(msg.to_string()),
                        }
                    }
                })
                .id();
            commands.entity(list).add_child(btn);
        }

        let close = commands
            .spawn((
                Button,
                Hovered::default(),
                Node {
                    width: Val::Px(160.0),
                    height: Val::Px(38.0),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(Color::srgb(0.24, 0.56, 0.36)),
                children![(
                    Text::new("Close [Esc]"),
                    TextFont { font_size: FontSize::Px(15.0), ..default() },
                    TextColor(Color::WHITE),
                )],
            ))
            .observe(|_: On<Activate>, mut next: ResMut<NextState<AppScreen>>| {
                next.set(AppScreen::Playing);
            })
            .id();
        commands.entity(root).add_child(close);
    }

    pub fn despawn_crafting_ui(mut commands: Commands, q: Query<Entity, With<CraftingRoot>>) {
        for e in &q {
            commands.entity(e).despawn();
        }
    }
}
