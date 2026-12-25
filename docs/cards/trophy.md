# Trophy card

[← Back to README](../../README.md) · [All docs](../README.md)

`card: trophy` shows **ranked trophies** for a GitHub profile. It is a port of [github-profile-trophy](https://github.com/ryo-ma/github-profile-trophy) by ryo-ma (MIT, see [THIRD_PARTY_NOTICES.md](../../THIRD_PARTY_NOTICES.md)).

<img alt="Trophy card, default theme" src="../assets/trophy-default.svg">

<img alt="Trophy card, onedark theme" src="../assets/trophy-onedark.svg">

<sub>Samples drawn from made-up data.</sub>

## Usage

A workflow with every option of this card, one step each, is in [examples/trophy.yml](../../examples/trophy.yml). Copy the steps you need.

```yaml
- uses: spatelpatidar/repobeats@main
  with:
    card: trophy
    user: spatelpatidar
    theme: onedark
    trophy_options: column=4&rank=-C
    token: ${{ secrets.GITHUB_TOKEN }}
    filename: trophy.svg
```

Command line: `repobeats --card trophy --user spatelpatidar --trophy-options "theme=onedark&column=4"`.

Server: `/trophy?username=spatelpatidar&theme=onedark`. The page at `/trophy` builds the URL.

A token is always needed.

## Test it on your machine

```bash
REPOBEATS_TOKEN=ghp_xxx cargo run --features server --bin repobeats-server
# open http://localhost:5100/trophy
```

## Options

| Option | Meaning | Default |
| --- | --- | --- |
| `theme` | `default`, `dracula`, `flat`, `onedark`, `gruvbox`, `monokai`, `nord`, `discord`, `chalk`, `alduin`, `darkhub`, `juicyfresh`, `oldie`, `buddhism`, `radical`, `onestar`, `algolia`, `gitdimmed`, `tokyonight`, `matrix`, `apprentice`, `dark_dimmed`, `dark_lover`, `kimbie_dark`, `aura` | `default` |
| `column` | Trophies per row, 1 to 100, or `-1` for all in one row | `8` |
| `row` | Most rows, 1 to 100. Trophies that do not fit are left out. | `3` |
| `margin-w`, `margin-h` | Space between trophies, 0 to 500 | `0` |
| `no-bg` | Transparent background | `false` |
| `no-frame` | No border | `false` |
| `title` | `Stars,Followers` shows only those; `-Stars,-Followers` hides them | all |
| `rank` | `S,AAA` shows only those ranks; `-C,-B` hides them | all |

The shared `animate=false` option stops the progress bar animation. `size` has no effect.

## Trophies

| Trophy | `C` | `B` | `A` | `AA` | `AAA` | `S` | `SS` | `SSS` |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Stars | 1 | 10 | 30 | 50 | 100 | 200 | 700 | 2000 |
| Commits (last year) | 1 | 10 | 100 | 200 | 500 | 1000 | 2000 | 4000 |
| Followers | 1 | 10 | 20 | 50 | 100 | 200 | 400 | 1000 |
| Issues | 1 | 10 | 20 | 50 | 100 | 200 | 500 | 1000 |
| PullRequest | 1 | 10 | 20 | 50 | 100 | 200 | 500 | 1000 |
| Repositories | 1 | 10 | 20 | 30 | 35 | 40 | 45 | 50 |
| Reviews (last year) | 1 | 3 | 8 | 20 | 30 | 45 | 57 | 70 |
| Experience (days / 100) | 2 | 6 | 11 | 18 | 28 | 40 | 55 | 70 |

Secret trophies, shown only once earned: `AllSuperRank` (the first seven rows all `S` or better), `MultiLanguage` (10 languages), `LongTimeUser` (10 years), `AncientUser` (2010 or earlier), `OGUser` (2008 or earlier), `Joined2020`, `Organizations` (3).

Stars, languages and the account's oldest date are read from the 50 most starred repositories the user owns, as in the original.

## Differences from github-profile-trophy

- A wrong theme or number is an error card. The original falls back to the default.
- `margin-w` and `margin-h` cannot be negative.
- Empty values such as `title=` are ignored.
- Redis and static regeneration are not ported. The server caches each user's data in memory for `REPOBEATS_CACHE_SECONDS`.
- Spare tokens are `GITHUB_TOKEN1` and `GITHUB_TOKEN2` on the server, tried when the main token is missing, rejected or rate limited.

## API

Every address the server has for this card. Replace `http://localhost:5100` with the address of your server, see [Graph server](../graph-server.md).

| Address | Returns | Key |
| --- | --- | --- |
| `GET /trophy?username=NAME` | The card as SVG. | No |
| `GET /trophy?username=NAME&format=json` | The facts of the user the card is drawn from. | Yes |
| `GET /options?card=trophy` | Every option of the card. | Yes |
| `GET /options?card=trophy&option=OPTION` | One option, such as `theme` or `locale`. | Yes |
| `GET /themes?card=trophy` | Every theme with its colors. | No |
| `GET /locales?card=trophy` | Every translated language. | No |
| `GET /trophy` | The page that builds the card URL. | No |

An address that needs a key takes `Authorization: Bearer YOUR_KEY` (or `X-API-Key: YOUR_KEY`), see [API keys](../api-keys.md).

```sh
curl -H "Authorization: Bearer YOUR_KEY" "http://localhost:5100/options?card=trophy&option=theme"
```

An error is `{"error": "..."}`: `400` for a wrong value, `401` without a valid key, `429` when your rate limit funnel is full.
