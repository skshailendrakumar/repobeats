# Examples

Workflows to copy into `.github/workflows/` of your repository. Each card has its own file, and in it every option has its own step, so you can copy only the steps you need. The Action runs on your runner and needs no server.

| Card | Workflow | Reads |
| --- | --- | --- |
| `activity` | [activity.yml](activity.yml) | a repository |
| `contributors` | [contributors.yml](contributors.yml) | a repository |
| `overview` | [overview.yml](overview.yml) | a repository |
| `languages` | [languages.yml](languages.yml) | a repository, or all repositories of a user |
| `graph` | [graph.yml](graph.yml) | a profile (token required) |
| `streak` | [streak.yml](streak.yml) | a profile (token required) |
| `stats` | [stats.yml](stats.yml) | a profile (token required) |
| `pin` | [pin.yml](pin.yml) | a repository |
| `gist` | [gist.yml](gist.yml) | a public gist |
| `trophy` | [trophy.yml](trophy.yml) | a profile (token required) |
| `hero` | [hero.yml](hero.yml) | a profile |
| `arcade` | [arcade.yml](arcade.yml) | a profile (token required) |
| `chat` | [chat.yml](chat.yml) (every option), [chat-card.yml](chat-card.yml) (three full scenarios) | a profile |
| several cards in one job | [repobeats.yml](repobeats.yml) | |

Options of a card go in `<card>_options` as one query string joined with `&`, for example `graph_options: days=31&area=true`. The options of every card are in [docs/cards](../docs/cards).

The workflows are checked by `cargo test --test examples_yml`: every option must be accepted by the card's parser, every theme must exist and every option name must be in the card's documentation.
