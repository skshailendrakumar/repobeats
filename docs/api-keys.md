# API keys

[← Back to README](../README.md) · [Graph server](graph-server.md)

The data API of the server is closed. Only people with a key on the server's allow list can use it.

## Which addresses need a key

| Needs a key | Open to everyone |
| --- | --- |
| `/options`, `/cards`, `/api/calendar`, and any card with `format=json` | Card images (SVG), pages, `/themes`, `/locales`, `/arcade/games`, `/arcade/options` |

## Settings

Set these as environment variables of the server. The server does not read a `.env` file by itself: put them in your host's **Environment** settings (or pass the file with `docker run --env-file .env`).

| Name | Default | Meaning |
| --- | --- | --- |
| `REPOBEATS_API_KEYS` | (empty, API closed) | The allow list: `name:key,name:key` |
| `REPOBEATS_API_KEY_MIN` | `24` | The fewest characters a key may have |
| `REPOBEATS_API_RATE_LIMIT` | `60` | Calls answered per user per minute |
| `REPOBEATS_API_QUEUE` | `20` | Calls of one user that can wait at once |

The server reads them only when it starts, so **restart or redeploy after every change**.

## Key rules

- You choose the key. The server only compares it, character by character. Upper and lower case differ.
- Use letters, digits, `-` and `_`. A key cannot contain a comma or spaces.
- Every name and every key is used once.
- A key shorter than `REPOBEATS_API_KEY_MIN` stops the server from starting. The log says which entry.

To allow shorter keys, set the minimum yourself:

```
REPOBEATS_API_KEY_MIN=8
REPOBEATS_API_KEYS=owner:mykey123
```

> **Before you lower it:** calls with a wrong key are not rate limited, so a short or guessable key can be found by trying many. Keys made with the commands below (48 characters) are safe.

## Make a key

Each command prints a new random key of 48 characters. Do not use an ordinary random function (such as `rand()` or `Math.random()`): its values can be predicted.

**PowerShell**

```powershell
$b = [byte[]]::new(24); [Security.Cryptography.RandomNumberGenerator]::Create().GetBytes($b); -join ($b | % { $_.ToString('x2') })
```

**Terminal (Linux, macOS, Git Bash)**

```sh
openssl rand -hex 24
```

**Python**

```python
import secrets
print(secrets.token_hex(24))
```

**JavaScript (Node.js)**

```js
const crypto = require('node:crypto');
console.log(crypto.randomBytes(24).toString('hex'));
```

**Ruby**

```ruby
require 'securerandom'
puts SecureRandom.hex(24)
```

**Dart**

```dart
import 'dart:math';

void main() {
  final random = Random.secure();
  print(List.generate(24, (_) => random.nextInt(256).toRadixString(16).padLeft(2, '0')).join());
}
```

**Rust** (add `getrandom = "0.3"` to `Cargo.toml`)

```rust
fn main() {
    let mut bytes = [0u8; 24];
    getrandom::fill(&mut bytes).expect("no random source");
    let key: String = bytes.iter().map(|b| format!("{b:02x}")).collect();
    println!("{key}");
}
```

**Go**

```go
package main

import (
	"crypto/rand"
	"encoding/hex"
	"fmt"
)

func main() {
	b := make([]byte, 24)
	if _, err := rand.Read(b); err != nil {
		panic(err)
	}
	fmt.Println(hex.EncodeToString(b))
}
```

## Manage users

The whole list is one value. The examples use `KEY1`, `KEY2` for real keys.

**Start with yourself**

```
REPOBEATS_API_KEYS=owner:KEY1
```

**Add a friend:** make a new key, add `,name:key` at the end, restart, and send your friend only their key, privately.

```
REPOBEATS_API_KEYS=owner:KEY1,rahul:KEY2
```

**Remove a friend:** delete their entry and restart.

**Change a key:** replace it, restart, then update whoever used it. The old key stops working at the restart.

Never commit keys to Git or post them in a chat. If a key is seen by someone else, change it.

## Call the API

Send the key in one of these headers. The `name:` part is **not** sent, only the key.

```
Authorization: Bearer KEY1
X-API-Key: KEY1
```

### Postman

1. Import `repobeats.postman_collection.json`, or create a collection.
2. Open the collection, **Variables**: set `apiKey` to your key (no `owner:`, no quotes) and `baseUrl` to your server, **without a `/` at the end**. Save.
3. Collection **Authorization**: type **Bearer Token**, token `{{apiKey}}`.
4. In each request, leave **Authorization** as **Inherit auth from parent**.
5. Send `GET {{baseUrl}}/options?card=graph`. You get `200`.

If an environment is selected and also has `apiKey`, it wins over the collection variable.

### curl

```sh
curl -H "Authorization: Bearer KEY1" "https://your-server.com/options?card=graph&option=theme"
```

In PowerShell write `curl.exe` instead of `curl`.

## When a call fails

| Answer | Why | Fix |
| --- | --- | --- |
| `401` `a valid API key is needed` | No key, a wrong key, `name:` sent with it, or the server has no list | Send only the key; check the server's variable and restart |
| `404` | The address is wrong, often `//` from a `/` at the end of `baseUrl` | Remove the last `/` |
| `429` | Your queue is full | Wait for the seconds in `Retry-After` |

If the server log says `the API is closed`, it did not receive `REPOBEATS_API_KEYS`.
