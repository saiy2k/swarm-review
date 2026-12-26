# Projects by Indian Bitcoiners

Checked on 24 December, starting from the [Bitshala fellowship page](https://bitshala.org/fellowship/), its [November newsletter](https://bitshala.org/blogs/newsletter-nov-2026/) and the [BOSS Summit agenda](https://bitshala.org/boss/), then GitHub and web searches. This is everything found, not a complete list. None of these projects has been contacted.

Most fellows work on projects that were started elsewhere, so there are two lists. Being a fellow doesn't prove someone is Indian, because the programme is also open to other countries. The "Link to India" column says what each entry rests on.

## Built in India, or closely linked to it

| Project | What it is | Link to India | Private reporting on GitHub |
|---|---|---|---|
| [cryobrick Compass](https://github.com/cryobrick/compass) | Wallet for feature phones, JavaScript | Its founder is a Bitshala fellow and [calls it an Indian startup](https://x.com/bitshala_org/status/2086702111765774532) | On |
| [Shroud](https://github.com/CypherCommons/shroud) | Silent Payments mobile wallet, forked from BlueWallet, TypeScript. Work in progress. Sister projects: [shroud-indexer](https://github.com/CypherCommons/shroud-indexer) and [silent-pay](https://github.com/Bitshala-Incubator/silent-pay) | Both fellows working on it list India on GitHub | On |
| [ngx_l402](https://github.com/ngx-l402/ngx-l402) | Lightning payments for web APIs, an Nginx module in Rust. Related: [l402_middleware](https://github.com/DhananjayPurohit/l402_middleware) | Two of its three main contributors are fellows. The lead's location is not confirmed | On |
| [Bitcoin Keeper](https://github.com/KeeperCommunity/bitcoin-keeper) | Multisig mobile wallet, TypeScript. Also [Keeper Desktop](https://github.com/KeeperCommunity/keeper-desktop), in Rust | Started by BitHyve, whose founder is [described as based in India](https://afrobitcoin.org/?p=6016). The company is also listed as UK-based | On (off for Desktop) |
| [OpenSwap](https://github.com/citadel-foss/openswap) (was Coinswap) | Private swaps between users, Rust. Beta, with experimental mainnet use | Bitshala's founder is a main contributor. It extends Chris Belcher's earlier work | Off. Reports go by email |
| [Bitcoin Tribe](https://github.com/bithyve/bitcoin-tribe) | Wallet for bitcoin and RGB assets, TypeScript | BitHyve, as above | Off |
| [Cypherock X1](https://github.com/Cypherock/x1_wallet_firmware) | Hardware wallet firmware, C. Supports many coins, not only bitcoin | [Announced from New Delhi as made in India](https://www.business-standard.com/content/specials/made-in-india-blockchain-cold-wallet-becomes-the-highest-rated-hardware-wallet-in-the-world-124010400749_1.html), in a company press release | Off. Has its own [bug bounty](https://www.cypherock.com/bug-bounty) |
| [Formstr](https://github.com/formstr-hq) | Forms, calendar, files and email on Nostr, TypeScript | Two fellows work on it. The lead's location is not confirmed | Off |
| [SeedSigner ESP32 bootloader](https://github.com/wolgwang1729/seedsigner-esp32-bootloader) | Secure boot for low-cost signing devices, C | A fellow's own project; lists New Delhi on GitHub | Off |
| [Lightning Soundbox](https://github.com/yantra-commons/Lightning-Soundbox) | Speaks payment confirmations for shops, C++ | Its GitHub organisation lists India | Off |
| [Sattle](https://github.com/sattle-tech/sattle) | Bill splitting over Lightning or UPI, TypeScript | Two fellows built it | Off |
| [Nostr Storage Orchestrator](https://github.com/itsmanasdash/nostr-storage-orchestrator) | Shared storage over Nostr, TypeScript | A fellow's own project | Off |
| [PlebQR India](https://github.com/anipy1/plebqr-india) | Pays Indian merchants over Lightning, Dart. Last updated in January | Made for India. The author's location is not confirmed | Off |

**Found, but not worth reviewing:** [rust-coinselect](https://github.com/Bitshala-Incubator/rust-coinselect) is archived, [nostr_console](https://github.com/vishalxl/nostr_console) is retired, and the [Post-Quantum Readiness Handbook](https://github.com/jainanubha/Post-Quantum-Bitcoin-Readiness-Handbook) and [Bitshala Learn](https://github.com/Bitshala-Incubator/bitshala-learn) are teaching material.

## Started elsewhere, with Bitshala fellows contributing

| Area | Projects |
|---|---|
| Wallets and signing devices | [ZEUS](https://github.com/ZeusLN/zeus), [Stable Channels](https://github.com/toneloc/stable-channels), [SeedSigner](https://github.com/SeedSigner/seedsigner), [Krux](https://github.com/selfcustody/krux), [Embit](https://github.com/diybitcoinhardware/embit), [bitcoin-vision](https://github.com/penlock-io/bitcoin-vision) |
| Libraries and ecash | [rust-esplora-client](https://github.com/bitcoindevkit/rust-esplora-client) (BDK), [Fedimint](https://github.com/fedimint/fedimint), its [SDK](https://github.com/fedimint/fedimint-sdk) and [Observer](https://github.com/fedimint/fedimint-observer) |
| Mining | [P2Poolv2](https://github.com/p2poolv2/p2poolv2), [Braidpool](https://github.com/braidpool/braidpool) |
| Nostr | [Nostream](https://github.com/cameri/nostream), [Shopstr](https://github.com/shopstr-eng/shopstr), [ContextVM](https://github.com/contextvm/sdk) |

Private reporting is on for rust-esplora-client, P2Poolv2, Nostream and Shopstr, and off for the others.

## Best fits for finding, after cryobrick

This is a suggestion, not a decision.

1. **ngx_l402:** Rust, very active, private reporting is on, and it has agent instructions.
2. **Shroud:** private reporting is on and it has tests. It shares code with BlueWallet, one of our target users, so a bug in the shared part would have to be reported privately to both.
3. **Bitcoin Keeper:** private reporting is on and it has tests. It is a live wallet, so it may want the private setting, which comes later.

OpenSwap is also a strong match, being Rust with tests, but its [contributing guide](https://github.com/citadel-foss/openswap/blob/HEAD/CONTRIBUTING.md) has a "No AI Slop" policy. Ask its maintainers before anything else.

Bitshala could introduce us to several of these maintainers at once.
