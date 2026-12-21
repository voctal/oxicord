use oxicord_api_types::v10::interactions::{ApplicationCommandOptionType, ApplicationCommandType};

use crate::{SlashCommandBuilder, SlashCommandChoiceBuilder, SlashCommandOptionBuilder};

#[test]
fn builds_nested_commands() {
    let command = SlashCommandBuilder::new("config", "Configure settings")
        .option(
            SlashCommandOptionBuilder::subcommand_group("theme", "Theme settings").option(
                SlashCommandOptionBuilder::subcommand("set", "Set theme").option(
                    SlashCommandOptionBuilder::string("color", "Theme color")
                        .required(true)
                        .choice(SlashCommandChoiceBuilder::new("Blue", "blue")),
                ),
            ),
        )
        .build();

    assert!(matches!(
        command.kind,
        Some(ApplicationCommandType::ChatInput)
    ));
    let group = &command.options.as_ref().unwrap()[0];
    assert!(matches!(
        group.kind,
        ApplicationCommandOptionType::SubCommandGroup
    ));
    let subcommand = &group.options.as_ref().unwrap()[0];
    let option = &subcommand.options.as_ref().unwrap()[0];
    assert!(matches!(option.kind, ApplicationCommandOptionType::String));
    assert_eq!(option.required, Some(true));
    assert_eq!(option.choices.as_ref().unwrap()[0].name, "Blue");
}

#[test]
fn choices_and_autocomplete_replace_each_other() {
    let option = SlashCommandOptionBuilder::integer("count", "Count")
        .choice(SlashCommandChoiceBuilder::new("One", 1))
        .autocomplete(true)
        .build();
    assert!(option.choices.is_none());
    assert_eq!(option.autocomplete, Some(true));

    let option = SlashCommandOptionBuilder::number("amount", "Amount")
        .autocomplete(true)
        .choice(SlashCommandChoiceBuilder::new("Half", 0.5))
        .build();
    assert!(option.autocomplete.is_none());
    assert_eq!(option.choices.as_ref().unwrap().len(), 1);
}

#[test]
fn builds_context_menu_commands() {
    use crate::ContextMenuCommandBuilder;

    for (command, expected) in [
        (
            ContextMenuCommandBuilder::user("Inspect user")
                .nsfw(true)
                .build(),
            ApplicationCommandType::User,
        ),
        (
            ContextMenuCommandBuilder::message("Inspect message").build(),
            ApplicationCommandType::Message,
        ),
    ] {
        assert_eq!(command.kind, Some(expected));
        assert!(command.description.is_none());
        assert!(command.options.is_none());
    }
}
