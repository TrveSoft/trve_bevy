# Trve Bevy Localization

> Handle loading, managing and swapping locales easily by wrapping `bevy_fluent`.

## Usage

Add the `LocalizationPlugin` to your application.

### Default Locale

Insert the `DefaultLocale` resource if you want to override the default locale.

```rust
app.insert_resource(DefaultLocale::new(langid!("es-AR")));
```

By default, `DefaultLocale` will try to use the system locale (by using the `sys_locale` crate) and use "en-US" as a fallback if not possible.

### Support Locales

To add supported locales to your app, insert the `SupportedLocales` resource, which expects a list of `LanguageIdentifier`s from the `unic_langid` crate.

You can use the `unic_langid::langid` macro to generate `LanguageIdentifier`s easily:

```rust
app.insert_resource(SupportedLocales::new([langid!("en-US"), langid!("es-AR")]));
```

### Components

If you are using the default features, you can access all the localizable components from this crate.

Adding these components to your entities will insert (if not present) and keep in sync their associated components:

`LocalizedName` -> `Name`

`LocalizedText` -> `Text`

`LocalizedText2d` -> `Text2d`

`LocalizedTextSpan` -> `TextSpan`

Example:

```toml
# .ftl file
main-title = My Trve App
```

```rust
// Bevy app
world.spawn((
    Node::default(),
    LocalizedText::new("main-title"),
));
```

Will spawn an Entity with the following component configuration:

```rust
Node { ... }
LocalizedText("main-title")
Text("My Trve App")
```

Changing the key or inserting a new `LocalizedText` will update the associated component (`Text` in this case) accordingly.

## Features

If you want more control over which features you want to enable check the following table:

| Feature     | Description                                                                      |
| ----------- | -------------------------------------------------------------------------------- |
| "text"      | Localizes Bevy `Text` components (UI) by enabling `LocalizedTextPlugin`.         |
| "text_2d"   | Localizes Bevy `Text2d` components by enabling `LocalizedText2dPlugin`.          |
| "text_span" | Localizes Bevy `TextSpan` components (UI) by enabling `LocalizedTextSpanPlugin`. |

`LocalizedNamePlugin` is always enabled.

## Bevy compatibility

| `bevy` Version | `trve_bevy_localization` Version |
| -------------- | -------------------------------- |
| 0.20           | 0.4                              |
| 0.19           | 0.2, 0.3                         |
| 0.18           | 0.1                              |
