# Hero card

[← Back to README](../../README.md) · [All docs](../README.md)

`card: hero` draws the first card of a profile README: your **photo as a mosaic**, your **name as a dot-matrix banner**, your **bio** and your **city**.

The name, the bio, the city and the photo come from your GitHub profile. Nothing needs to be typed twice: change the profile and run the Action again.

<img alt="Hero card, ember theme" src="../assets/hero-ember.svg">

Other looks: the `ice` theme and `portrait_color=original` (the real colors of the photo).

<img alt="Hero card, ice theme" src="../assets/hero-ice.svg">

<img alt="Hero card, original photo colors" src="../assets/hero-ember-original.svg">

## The portrait follows the real image

The photo is cut into a grid of cells (36 x 36 by default), one color per cell. Two things keep it true to the original:

- **Shape.** The background color is read from the border of the photo and cells close to it fade into the card, so what is left is the silhouette of the person, not a bright square.
- **Shading.** The lightness of each cell is the lightness of the photo there. With `portrait_color=theme` (the default) it is drawn in the tones of the theme, from shadow to highlight, stretched so the face uses the whole range. With `portrait_color=original` each cell keeps the real color of the photo.

## Usage

A workflow with every option of this card, one step each, is in [examples/hero.yml](../../examples/hero.yml). Copy the steps you need.

```yaml
- uses: spatelpatidar/repobeats@main
  with:
    card: hero
    user: spatelpatidar
    theme: ember
    hero_options: portrait_color=original
    filename: hero.svg
    output_action: none
```

A token is optional for a public profile. To use a photo from your repository instead of the profile photo, set `hero_image: assets/me.png`.

Command line:

```bash
repobeats --card hero --user spatelpatidar --hero-options "theme=ice" --filename hero.svg
repobeats --card hero --user spatelpatidar --hero-image me.png
```

## Options

| Option | Meaning | Default |
| --- | --- | --- |
| `theme` | `ember`, `matrix`, `ice`, `violet`, `mono` | `ember` |
| `accent` | A hex color that replaces the theme's accent | theme |
| `name` | The text of the banner. Up to 24 characters, drawn in capitals. A long name with spaces wraps onto two lines. | profile name, else the login |
| `description` | The line under the banner. Up to two lines of 60 characters. | profile bio |
| `location` | The city | profile location |
| `portrait_color` | `theme` or `original` | `theme` |
| `cells` | Cells per side of the portrait, 12 to 64. More cells show more detail. | `36` |
| `hide_portrait` | Draw the banner only | `false` |
| `hide_border` | No border | `false` |

`size` scales the card and `animate=false` draws it without the entrance animation. The `--theme` flag is read from the hero themes for this card.

## Privacy

The photo is downloaded with a request that carries no token, so the token never goes to the image host. If the photo cannot be fetched, the card is drawn with an empty portrait and the message is printed to the log.

## API

Every address the server has for this card. Replace `http://localhost:5100` with the address of your server, see [Graph server](../graph-server.md).

| Address | Returns | Key |
| --- | --- | --- |
| `GET /hero?username=NAME` | The card as SVG. | No |
| `GET /hero?username=NAME&format=json` | The facts of the user the card is drawn from. | Yes |
| `GET /options?card=hero` | Every option of the card. | Yes |
| `GET /options?card=hero&option=OPTION` | One option, such as `theme` or `size`. | Yes |
| `GET /themes?card=hero` | Every theme with its colors. | No |
| `GET /hero` | The page that builds the card URL. | No |

An address that needs a key takes `Authorization: Bearer YOUR_KEY` (or `X-API-Key: YOUR_KEY`), see [API keys](../api-keys.md).

```sh
curl -H "Authorization: Bearer YOUR_KEY" "http://localhost:5100/options?card=hero&option=theme"
```

An error is `{"error": "..."}`: `400` for a wrong value, `401` without a valid key, `429` when your rate limit funnel is full.
