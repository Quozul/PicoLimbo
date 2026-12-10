# Scoreboard <Badge type="warning" text="1.21+" />

Displaying a sidebar scoreboard to every player joining the limbo server.
This is helpful to show information about the limbo itself, such as the number of connected players or how long the server has been running.

Representing the `[scoreboard]` section in `server.toml`.

## Enabled

When setting `enabled` to `true` you must define the `title` as well as the `lines` displayed in the sidebar.

:::code-group
```toml [server.toml] {2}
[scoreboard]
enabled = true
title = "<bold>PicoLimbo</bold>"
lines = [
    "<gray>Players: <white>%online%/%max_players%</white></gray>",
]
```
:::

You can disable the scoreboard completely by setting `enabled` to `false`. In this case, you don't have to define the other properties.

:::code-group
```toml [server.toml] {2}
[scoreboard]
enabled = false
```
:::

## Title

The text displayed on top of the sidebar.
The title supports [MiniMessage formatting](/customization/message-formatting.html) for colors and styling.

:::code-group
```toml [server.toml] {3}
[scoreboard]
enabled = true
title = "<bold><gold>PicoLimbo</gold></bold>"
```
:::

## Lines

The lines displayed in the sidebar, from top to bottom, at most 15 lines are supported by the client.
Lines support [MiniMessage formatting](/customization/message-formatting.html) and the following placeholders are replaced when a player joins:

| Placeholder | Description |
| --- | --- |
| `%online%` | Number of connected players |
| `%max_players%` | Maximum player count configured in `server_list.max_players` |

:::code-group
```toml [server.toml] {4}
[scoreboard]
enabled = true
lines = ["<gray>Players: <white>%online%</white></gray>"]
```
:::

The scoreboard is only sent to clients running Minecraft 1.21 or above, older versions are ignored since the packet layout differs.
