# Arcade card

[← Back to README](../../README.md) · [All docs](../README.md)

The contribution calendar of a GitHub profile, played as a game. The SVG animates without scripts, so it works in a README.

| Game | What happens |
| --- | --- |
| `crane` (default) | A crane places one container per active day in random order, bottom row first. |
| `snake` | A snake eats the active days, then they grow back. |
| `bricks` | A paddle and ball break every active day. |

<img alt="Crane, flat" src="../assets/arcade-crane.svg">
<img alt="Crane, 3D" src="../assets/arcade-crane-3d.svg">
<img alt="Snake" src="../assets/arcade-snake.svg">
<img alt="Brick breaker" src="../assets/arcade-bricks.svg">

## Use it

A workflow with every option of this card, one step each, is in [examples/arcade.yml](../../examples/arcade.yml). Copy the steps you need.

```yaml
- uses: spatelpatidar/repobeats@v0
  with:
    token: ${{ secrets.GITHUB_TOKEN }}
    user: YOUR_NAME
    card: arcade
    arcade_options: game=crane&view=3d&theme=auto
    filename: arcade.svg
    output_action: commit
```

The `arcade` card is available from the first release that includes it.

Command line (from the source):

```bash
GITHUB_TOKEN=ghp_xxx cargo run --release --bin repobeats -- --card arcade --user YOUR_NAME \
  --arcade-options "game=snake&theme=ocean" --filename snake.svg
```

HTTP server: `GET /arcade?username=YOUR_NAME&game=crane&view=3d`. Open `/arcade` without a username for the page that builds the card URL.

## Options

| Name | Default | Notes |
| --- | --- | --- |
| `game` | `crane` | `crane`, `snake` or `bricks`. |
| `view` | `flat` | `flat` or `3d`. Only the crane has `3d`: a gantry rolls on rails, its trolley slides, the container is lowered. |
| `theme` | `dark` | `dark`, `light`, `auto` (follows the viewer's system), `halloween`, `ocean`, `neon`, `dracula`, `github`, `github-dark`, `github-halloween`, `github-halloween-dark`, `dracula-green`. `github` and `github-halloween` use GitHub's own calendar colors and follow the viewer's light or dark setting. |
| `speed` | `1` | 0.25 to 4. |
| `fill` | `layers` | Crane order. `layers` fills the bottom row first. `columns` picks random weeks and stacks each from the bottom. |
| `pick` | `multiple` | What the crane carries (crane only, flat and `3d`). `multiple` carries a whole day as one container. `single` carries one block at a time, in random order like containers loaded onto a ship (a day's blocks still go on lowest first, and `fill` does not apply), at a calmer pace; the day gets one colour level darker with each block, like the profile calendar. A day never gets more blocks than contributions, and the last block lands on the real colour. |
| `seed` | `7` | Changes the random order. |
| `hide_border` | `false` | |

`size` sets the width and `animate: false` draws the finished calendar. Viewers with reduced motion also get the finished calendar. `colors` is not read by this card.

## Loop length and file size

A loop depends on how many days are active. With about 200 active days at speed 1, the flat crane takes about 3 minutes and the 3D crane about 5.5. The 3D crane file is about 650 KB, the others 100 to 150 KB.
