# Contributors card

[← Back to README](../../README.md) · [All docs](../README.md)

`card: contributors` ranks the people who contributed in the period, with a bar and a share for each one.

<img alt="Contributors card" src="../assets/contributors-dark.svg">

## What it shows

Up to 10 contributors for the period, each with a bar and their share of the total.

## Usage

A workflow with every option of this card, one step each, is in [examples/contributors.yml](../../examples/contributors.yml). Copy the steps you need.

```yaml
- uses: spatelpatidar/repobeats@v0.3.0
  with:
    token: ${{ secrets.GITHUB_TOKEN }}
    repo: owner/name
    card: contributors
    period: 90
    theme: dark
    filename: contributors.svg
```

## Options that matter here

| Option | Notes |
| --- | --- |
| `period` | `7`, `14`, `30`, `90`, `180` or `365` days. Default `30`. |
| `theme` / `colors` | See [Themes and colors](../themes-and-colors.md). The primary color (`colors[1]`) draws the names and bars. |
| `max_pages` | Raise it on busy repositories. |

## API cost

Same as the [activity card](activity.md): commits and issues for 730 days, paged. Pass a token on busy repositories.

## Privacy note

The card contains the GitHub login (or commit author name) of each contributor. See [Tokens and privacy](../tokens.md#what-ends-up-in-the-svg).

## Advanced colors

`style_options` (a query string, or URL parameters on the server) sets the background and the color of single parts: `bg_color` (hex, `transparent` or a gradient such as `35,4158d0,c850c0`), `border_color`, `panel_color`, `title_color`, `text_color`, `muted_color`, `primary_color`, `secondary_color` and `tertiary_color`. See [Advanced colors](../themes-and-colors.md#advanced-colors). The web page has the same options in its Advanced section.

```yaml
    style_options: bg_color=35,4158d0,c850c0&title_color=ffffff
```

## Language

`locale=` translates the card. Add it to the card URL on the server, or to `style_options` in the Action. The default is `en`. The server lists the 64 translated codes at `/locales?card=contributors`. Codes work as on [Locales](locales.md). Other language codes are drawn in English. Numbers and contributor names stay as they are.
