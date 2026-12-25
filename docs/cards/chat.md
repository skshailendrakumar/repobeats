# Chat card

[← Back to README](../../README.md) · [All docs](../README.md)

`card: chat` draws a **chat conversation** about a GitHub profile: the name and picture come from GitHub, and up to **5 messages from the visitor and 5 from you** fill the two sides. The message box can look like the default repobeats card, WhatsApp, iMessage, Instagram, Telegram or Messenger.

<img alt="Chat card" src="../assets/chat-default.svg">

<sub>Illustrative sample drawn from made-up data.</sub>

| Part | Where it comes from |
| --- | --- |
| Name, picture | `GET /users/{user}`. The name falls back to the login, the picture to a circle with initials. `avatar=none` hides it, `avatar=https://…` uses another image. |
| Status | `status=`, else "online" in the language of `locale`. |
| Label (top right) | `label=`, else "ABOUT ME" in the language of `locale`. |
| Messages | `chat_messages`, `chat_file`, or a conversation made from the profile (bio, repositories, stars, followers, top languages, location, latest repository, blog). |

A token is not required for a public profile (GitHub allows 60 requests an hour per IP address without one, see [Tokens](../tokens.md)).

The card **loops**: before each message a bubble with three bouncing dots (the typing indicator) appears on that side, the message pops in, and after all 10 messages are shown the card fades and starts again. `animate: false` gives a still card with all messages shown; so does a viewer with reduced-motion turned on. See [Animation](../animation.md).

## Usage

```yaml
- uses: spatelpatidar/repobeats@v0
  with:
    card: chat
    user: YOUR-USERNAME
    theme: dark
    chat_options: layout=whatsapp&locale=fr
    filename: chat-card.svg
    output_action: commit
```

Then show it in a README with `![Chat card](chat-card.svg)`. A workflow with every option of this card, one step each, is in [examples/chat.yml](../../examples/chat.yml). A shorter one with three complete scenarios is in [examples/chat-card.yml](../../examples/chat-card.yml).

## Try it without a workflow

The [server](../graph-server.md) draws the card live, so you can test a look before you write a workflow:

- `/chat` is a page with a username box, every option, a live preview and the Markdown, HTML and workflow snippets. Before you enter a username it shows a random sample card.
- `GET /chat?username=octocat&layout=whatsapp&theme=dracula&locale=hi` returns the card as an SVG. It takes the same options as `chat_options`, plus `messages` (lines starting with `<` or `>`, URL-encoded) and `animate=false`. `avatar=https://…` is refused there (the server fetches only the GitHub avatar); use it in the Action.
- `/chat/sample.svg` draws a card of made-up data.

> The card needs a repobeats release that contains it. Until then, use `spatelpatidar/repobeats@main`.

## Options (`chat_options`)

A query string such as `layout=imessage&theme=nord&locale=de&show_time=false`.

| Option | Default | Meaning |
| --- | --- | --- |
| `layout` | `default` | `default`, `whatsapp`, `imessage`, `instagram`, `telegram`, `messenger`. Aliases: `wa`, `ios`/`messages`/`sms`, `ig`/`insta`, `tg`, `fb`/`facebook`, `repobeats`. |
| `theme` | `dark` | `dark` and `light` use the native colors of the layout. Other themes: `dracula`, `nord`, `tokyo-night`, `github-dimmed`, `solarized-light`, `sunset`, `emerald`, `ultraviolet`, `neon-nights`, `aurora`, `radical`, `mono`, `rose`. `theme` in the action input is used too; `theme=` here wins. |
| `locale` | `en` | `en`, `hi`, `te`, `es`, `fr`, `de`, `pt-br`, `it`, `nl`, `id`, `tr`, `ru`, `ar` (right to left), `ja`, `cn`, `kr`. Translates the status, the label, the input hint and the generated conversation. Another valid language code gives English. |
| `name`, `status`, `label` | from GitHub / locale | Override the texts. |
| `avatar` | `github` | `none` or an `https://` image URL (PNG, JPEG, GIF or WebP, up to 2 MB). |
| `messages` | | The conversation, see below. |
| `show_time` | `true` | Times under the bubbles (WhatsApp, Telegram) or in them. |
| `time` | `9:41` | The first time shown. |
| `show_input` | per layout | The message input bar at the bottom. |
| `hide_border` | `false` | No border around the card. |
| `width` | `1280` | 480 to 1600. The height follows the content. |
| `border_radius` | per layout | Corner radius of the card. |
| `bg_color`, `header_color`, `text_color`, `sent_color`, `sent_text_color`, `recv_color`, `accent_color` | from theme | Hex colors, without `#`. |

An unknown `layout`, `theme`, `locale` or a bad boolean is an error. A bad number or color is ignored.

## Messages

One message per line. A line that starts with `<` is the **visitor** (left), a line that starts with `>` is **you** (right). The first 5 of each side are used, each cut at 220 characters.

```yaml
- uses: spatelpatidar/repobeats@v0
  with:
    card: chat
    user: YOUR-USERNAME
    chat_messages: |
      < Hi! What do you build?
      > Rust tools and GitHub Actions.
      < Anything open source?
      > Everything, come say hi.
```

`chat_messages` beats `chat_file`, which beats the generated conversation. `messages=` in `chat_options` beats all of them (use `%0A` for a new line).

## Content file (`chat_file`)

A JSON file in your repository, read after `actions/checkout`:

```json
{
  "name": "Mona Octocat",
  "status": "online · usually replies in a commit",
  "label": "ABOUT ME",
  "avatar": "none",
  "messages": "< Hi!\n> Hello!",
  "locales": {
    "hi": { "status": "ऑनलाइन", "messages": "< नमस्ते!\n> नमस्कार!" }
  }
}
```

Every key is optional. `messages` is a string in the format above or an array of such lines. `locales.<id>` overrides the same keys when `locale` matches, so one file serves several cards. Precedence: query options, `chat_messages`, the file, then the generated conversation.

## Samples

| WhatsApp | iMessage | Instagram |
| --- | --- | --- |
| <img alt="WhatsApp" src="../assets/chat-whatsapp-dark.svg"> | <img alt="iMessage" src="../assets/chat-imessage-dark.svg"> | <img alt="Instagram" src="../assets/chat-instagram-dark.svg"> |

| Telegram | Messenger | Hindi, Dracula |
| --- | --- | --- |
| <img alt="Telegram" src="../assets/chat-telegram-dark.svg"> | <img alt="Messenger" src="../assets/chat-messenger-dark.svg"> | <img alt="Hindi" src="../assets/chat-locale-hi.svg"> |

Regenerate them with `CHAT_SAMPLES_DIR=out cargo test --test chat_card write_samples -- --ignored`.

## API

Every address the server has for this card. Replace `http://localhost:5100` with the address of your server, see [Graph server](../graph-server.md).

| Address | Returns | Key |
| --- | --- | --- |
| `GET /chat?username=NAME` | The card as SVG. | No |
| `GET /chat?username=NAME&format=json` | The facts of the user the card is drawn from. | Yes |
| `GET /options?card=chat` | Every option of the card. | Yes |
| `GET /options?card=chat&option=OPTION` | One option, such as `theme` or `layout`. | Yes |
| `GET /themes?card=chat` | Every theme with its colors. | No |
| `GET /locales?card=chat` | Every translated language. | No |
| `GET /chat/sample.svg` | A card of made-up data. | No |
| `GET /chat` | The page that builds the card URL. | No |

An address that needs a key takes `Authorization: Bearer YOUR_KEY` (or `X-API-Key: YOUR_KEY`), see [API keys](../api-keys.md).

```sh
curl -H "Authorization: Bearer YOUR_KEY" "http://localhost:5100/options?card=chat&option=theme"
```

An error is `{"error": "..."}`: `400` for a wrong value, `401` without a valid key, `429` when your rate limit funnel is full.
