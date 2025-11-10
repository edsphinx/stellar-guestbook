# Stellar Guestbook - Example Smart Contract

A production-ready guestbook smart contract for Stellar Soroban built with [Scaffold Stellar](https://github.com/theahaco/scaffold-stellar).

Leave your mark on the blockchain! This guestbook contract allows users to sign with messages, creating a permanent record of their thoughts and greetings.

Perfect for:
- 📚 Learning Stellar smart contract development
- 🎨 Social interaction demos
- 🧪 Testing ContractForge marketplace
- 🚀 Community building applications
- 📝 Public message boards

## Features

### Core Functions

```rust
// Initialize with admin
__constructor(admin: Address)

// Read operations (no auth required)
get_message(id: u32) -> Message
get_messages(start: u32, limit: u32) -> Vec<Message>
get_user_messages(user: Address) -> Vec<Message>
get_latest_messages(limit: u32) -> Vec<Message>
get_message_count() -> u32
get_user_message_count(user: Address) -> u32
get_admin() -> Address

// Write operations (require user auth)
sign(user: Address, message: String) -> u32

// Admin operations (require admin auth)
delete_message(id: u32) -> ()
```

### Key Features

- **Public Signing**: Anyone can leave a message
- **Message Persistence**: All messages stored permanently on-chain
- **User History**: Track all messages from a specific user
- **Pagination**: Efficiently retrieve messages in batches
- **Admin Moderation**: Remove inappropriate content
- **Event Emissions**: Real-time updates for UI
- **Length Validation**: Messages limited to 500 characters
- **Timestamp Recording**: Each message includes blockchain timestamp

## Quick Start

### Prerequisites

```bash
# Install Rust
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh

# Add wasm32 target
rustup target add wasm32-unknown-unknown

# Install Stellar CLI
cargo install stellar-cli --locked
```

### Installation

```bash
# Clone the repository
git clone https://github.com/edsphinx/stellar-scaffold-example
cd stellar-scaffold-example/guestbook

# Build the contract
cargo build --target wasm32-unknown-unknown --release

# Run tests
cargo test
```

### Development Workflow

```bash
# Start local network
stellar network start local

# Deploy
stellar contract deploy \
  --source me \
  --network local \
  --wasm target/wasm32-unknown-unknown/release/guestbook.wasm \
  -- \
  --admin GCXXXXXXXX...

# Sign the guestbook
stellar contract invoke \
  --id CXXXXXXXX... \
  --source me \
  --network local \
  -- \
  sign \
  --user GCXXXXXXXX... \
  --message "Hello, Stellar!"
```

## Contract Details

### Message Structure

```rust
pub struct Message {
    pub id: u32,              // Unique message ID
    pub author: Address,      // Signer's address
    pub content: String,      // Message content (max 500 chars)
    pub timestamp: u64,       // Ledger timestamp
}
```

### Storage Keys

```rust
pub enum DataKey {
    Admin,                       // Admin address
    MessageCount,                // Total message counter
    Message(u32),                // Message by ID
    UserMessages(Address),       // User's message IDs
    UserMessageCount(Address),   // Total messages per user
}
```

### Events

```rust
// Emitted when a user signs
MessageSignedEvent {
    id: u32,
    author: Address,
    timestamp: u64,
}

// Emitted when admin deletes a message
MessageDeletedEvent {
    id: u32,
    admin: Address,
}
```

### Error Codes

```rust
pub enum Error {
    Unauthorized = 1,       // Caller not authorized
    MessageTooLong = 2,     // Message exceeds 500 chars
    EmptyMessage = 3,       // Message is empty
    MessageNotFound = 4,    // Message ID doesn't exist
    TooManyMessages = 5,    // User exceeded 100 messages
}
```

### Limits

- **Max Message Length**: 500 characters
- **Max Messages Per User**: 100 messages

## Usage Examples

### JavaScript/TypeScript

```typescript
import { GuestbookClient } from './packages/guestbook';

const client = new GuestbookClient({
  contractId: 'CXXXXXXXX...',
  networkPassphrase: 'Test SDF Network ; September 2015',
  rpcUrl: 'https://soroban-testnet.stellar.org'
});

// Sign the guestbook
const messageId = await client.sign({
  user: userAddress,
  message: 'Hello from Stellar!'
});

// Get a specific message
const message = await client.get_message({ id: messageId });
console.log('Message:', message.content);
console.log('Author:', message.author);
console.log('Timestamp:', new Date(message.timestamp * 1000));

// Get latest messages
const latest = await client.get_latest_messages({ limit: 10 });
latest.forEach(msg => {
  console.log(`${msg.author}: ${msg.content}`);
});

// Get all messages from a user
const userMessages = await client.get_user_messages({
  user: userAddress
});

// Get message count
const total = await client.get_message_count();
console.log('Total messages:', total);

// Admin: Delete a message
await client.delete_message({ id: messageId });
```

### Rust Tests

```rust
#[test]
fn test_sign_message() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let user = Address::generate(&env);

    let guestbook = create_guestbook_contract(&env, &admin);

    let message = String::from_str(&env, "Hello, Stellar!");
    let message_id = guestbook.sign(&user, &message);

    assert_eq!(message_id, 1);
    assert_eq!(guestbook.get_message_count(), 1);

    let stored = guestbook.get_message(&message_id);
    assert_eq!(stored.content, message);
}
```

## Testing

```bash
# Run all tests
cargo test

# Run with output
cargo test -- --nocapture

# Run specific test
cargo test test_sign_message

# Test coverage
cargo tarpaulin --out Html
```

### Test Coverage

- ✅ Initialization
- ✅ Signing messages
- ✅ Multiple users
- ✅ Pagination
- ✅ User message retrieval
- ✅ Latest messages
- ✅ Message deletion (admin)
- ✅ Empty message validation
- ✅ Message length validation
- ✅ Nonexistent message handling
- ✅ Event emissions

## Integration with ContractForge

### Publishing Metadata

```json
{
  "name": "Social Guestbook",
  "description": "A blockchain guestbook where anyone can leave their mark. Perfect for community engagement and social experiments.",
  "version": "0.1.0",
  "category": "Utility",
  "tags": ["guestbook", "social", "messaging", "community", "scaffold-stellar"],
  "source_url": "https://github.com/edsphinx/stellar-scaffold-example",
  "documentation_url": "https://github.com/edsphinx/stellar-scaffold-example#readme",
  "license": "Apache-2.0"
}
```

### Demo Scenarios

1. **Community Guestbook**
   - Deploy on testnet
   - Share with community
   - Watch messages come in real-time

2. **Event Sign-In**
   - Conference or meetup check-in
   - Participants leave messages
   - Permanent record of attendance

3. **Social Experiment**
   - See what people write
   - Analyze message patterns
   - Community sentiment

## Project Structure

```
stellar-guestbook-example/
├── contracts/
│   └── guestbook/
│       ├── src/
│       │   ├── lib.rs          # Main contract code
│       │   └── test.rs         # Comprehensive tests
│       └── Cargo.toml
├── Cargo.toml                  # Workspace config
├── environments.toml           # Network configurations
├── README.md                   # This file
└── LICENSE                     # Apache-2.0
```

## Why This Contract is Great for Demos

1. **Social Interaction**: Users naturally engage with guestbooks
2. **Immediate Feedback**: See messages appear instantly
3. **Multiple Users**: Demonstrates concurrent interactions
4. **Real Content**: Actual messages, not just numbers
5. **Moderation Example**: Shows admin capabilities
6. **Practical Use Case**: Everyone understands guestbooks

## Deployment

### Testnet

```bash
# Build optimized WASM
cargo build --target wasm32-unknown-unknown --release

# Deploy
stellar contract deploy \
  --source testnet-user \
  --network testnet \
  --wasm target/wasm32-unknown-unknown/release/guestbook.wasm \
  -- \
  --admin GCXXXXXXXX...

# Test it
stellar contract invoke \
  --id CXXXXXXXX... \
  --source testnet-user \
  --network testnet \
  -- \
  sign \
  --user GCXXXXXXXX... \
  --message "First message on testnet!"
```

## Security Considerations

1. **Message Moderation**: Admin can delete inappropriate content
2. **Rate Limiting**: Users limited to 100 messages
3. **Length Validation**: Messages capped at 500 characters
4. **Authorization**: All writes require signature
5. **No Editing**: Messages are immutable once posted

## Future Enhancements

Potential improvements:

- [ ] Reactions/likes on messages
- [ ] Reply threading
- [ ] Message categories/tags
- [ ] User reputation system
- [ ] IPFS integration for longer content
- [ ] Message encryption options
- [ ] Donation/tipping for messages

## Resources

- 📖 [Soroban Documentation](https://soroban.stellar.org/docs)
- 🏗️ [Scaffold Stellar](https://github.com/theahaco/scaffold-stellar)
- 🎓 [Stellar Tutorials](https://developers.stellar.org/docs/learn)
- 💬 [Stellar Discord](https://discord.gg/stellar)
- 🔨 [ContractForge](https://github.com/edsphinx/contract-forge-claude-tests)

## Contributing

Contributions welcome! Please read [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

## License

Apache-2.0 License - see [LICENSE](LICENSE) for details

## Author

Built by the ContractForge team as an example for the Stellar developer community.

---

**⭐ Leave your mark on the blockchain!**

**🚀 Deploy on [ContractForge](https://contractforge.dev) with one click!**
