# Solana Anchor CRUD Program
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)

### Features
- Each journal entry is stored as a Solana account derived with a **Program Derived Address (PDA)**:
  - Seeds: `[owner_pubkey, title_bytes]`
  - This ensures uniqueness per `(owner, title)` pair and prevents collisions.
- Dynamic account sizing:
  - The account space is calculated as:
    ```
    8 (discriminator) +
    32 (owner pubkey) +
    4 + len(title) +
    4 + len(message) +
    1 (bump)
    ```
  - Supports **reallocation** on updates if the message length grows.
- PDA derivation ensures each entry is uniquely tied to its owner.
- Access control:
  - Only the entry owner can update or delete.
  - `close = owner` refunds rent when deleted.

### Instructions:
  - **Create**: Initialize a new journal entry
  - **Update**: Modify the message
  - **Delete**: Close the account and refund lamports

![CRUD program diagram](docs/anchor_crud_program_diagram.png)
