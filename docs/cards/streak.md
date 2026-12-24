# Streak card

[← Back to README](../../README.md) · [All docs](../README.md)

`card: streak` shows three numbers for a **GitHub profile**: total contributions, the current streak and the longest streak. The rules, layout, options and the 167 themes follow [github-readme-streak-stats](https://github.com/DenverCoder1/github-readme-streak-stats) (MIT, see [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md)).

<img alt="Streak card" src="../assets/streak-radical.svg">

<sub>Illustrative sample drawn from made-up data, not a real profile.</sub>

A day counts when it has at least one contribution (the same numbers as the green squares on the profile). Today may still be empty without ending the current streak. The data is read since the account was made: one GraphQL request for the contribution years, then one per year.

## Usage

A workflow with every option of this card, one step each, is in [examples/streak.yml](../../examples/streak.yml). Copy the steps you need.

Set `user` and put the options in `streak_options` as a query string. A token is required, see [Tokens](../tokens.md).

```yaml
- uses: spatelpatidar/repobeats@main
  with:
    card: streak
    user: spatelpatidar
    theme: radical
    streak_options: mode=weekly&hide_border=true
    token: ${{ secrets.GITHUB_TOKEN }}
    filename: streak.svg
```

On the server: `/streak?username=spatelpatidar&theme=radical`. The page at `/streak` builds the URL and has three deployment options for the result: **Markdown**, **HTML**, and **GitHub Actions**. The last one gives a ready workflow for `.github/workflows/streak-stats.yml` in your profile repository. It runs every day, draws `streak.svg` with this Action and commits it. For private contributions, put a token of that user in a secret named `STREAK_STATS_TOKEN` and use it in place of `GITHUB_TOKEN`.

The page has a date format picker, weekday buttons for `exclude_days` (daily mode only) and an **Advanced options** section: pick a solid or gradient background (angle and two colors), then add any of the eleven colors one by one. Each added color becomes the matching query option, so what you see in the preview is what the URL, the HTML and the workflow carry.

The server also accepts `disable_animations=true`, the name github-readme-streak-stats uses, next to `animate=false`.

## Options

| Option | Meaning | Default |
| --- | --- | --- |
| `theme` | One of the 167 themes, such as `radical`, `tokyonight`, `dracula`. `_` and case are forgiven. | `default` |
| `mode` | `daily` or `weekly` (a week runs Sunday to Saturday) | `daily` |
| `starting_year` | Count only from this year | account start |
| `exclude_days` | Weekdays that do not break a streak, `Sun,Sat` (daily mode) | none |
| `hide_total_contributions`, `hide_current_streak`, `hide_longest_streak` | Hide a column | `false` |
| `short_numbers` | `1.2K` instead of `1,234` | `false` |
| `card_width`, `card_height` | Size in pixels (minimum 100 per column, height 170 to 1000) | 495 x 195 |
| `border_radius`, `hide_border` | Corners and border | 4.5, `false` |
| `date_format` | PHP style, such as `j M[, Y]` (text in `[]` is left out for dates of this year) | `M j[, Y]` |
| `background`, `border`, `stroke`, `ring`, `fire`, `currStreakNum`, `sideNums`, `currStreakLabel`, `sideLabels`, `dates`, `excludeDaysLabel` | Colors as hex or a CSS color name. `background` also takes a gradient `45,8a2386,e94056,f27120` | the theme |

## Limits

- English labels only, and dates in UTC.
- Private contributions show only when the token belongs to that user and the profile shows them.

## Language

`locale=` translates the card. Add it to the card URL on the server, or to `streak_options` in the Action. The default is `en`. The server lists the 64 translated codes at `/locales?card=streak`. Codes work as on [Locales](locales.md). Other language codes are drawn in English. Translated cards write dates the way the language does. A custom `date_format` still works, with translated month and day names.

## API

Every address the server has for this card. Replace `http://localhost:5100` with the address of your server, see [Graph server](../graph-server.md).

| Address | Returns | Key |
| --- | --- | --- |
| `GET /streak?username=NAME` | The card as SVG. | No |
| `GET /streak?username=NAME&format=json` | The numbers the card is drawn from. | Yes |
| `GET /options?card=streak` | Every option of the card. | Yes |
| `GET /options?card=streak&option=OPTION` | One option, such as `theme` or `locale`. | Yes |
| `GET /themes?card=streak` | Every theme with its colors. | No |
| `GET /locales?card=streak` | Every translated language. | No |
| `GET /streak` | The page that builds the card URL. | No |

An address that needs a key takes `Authorization: Bearer YOUR_KEY` (or `X-API-Key: YOUR_KEY`), see [API keys](../api-keys.md).

```sh
curl -H "Authorization: Bearer YOUR_KEY" "http://localhost:5100/options?card=streak&option=theme"
```

An error is `{"error": "..."}`: `400` for a wrong value, `401` without a valid key, `429` when your rate limit funnel is full.
