#![no_std]

use soroban_sdk::{contract, contracterror, contractevent, contractimpl, contracttype, Address, Env, String, Vec};

const MAX_MESSAGE_LENGTH: u32 = 500;
const MAX_MESSAGES_PER_USER: u32 = 100;

/// Storage keys for the contract
#[contracttype]
#[derive(Clone)]
pub enum DataKey {
    /// Admin address
    Admin,
    /// Total message counter
    MessageCount,
    /// Message by ID
    Message(u32),
    /// User's message IDs
    UserMessages(Address),
    /// Total messages by user
    UserMessageCount(Address),
}

/// Error types for the contract
#[contracterror]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
#[repr(u32)]
pub enum Error {
    /// Caller is not authorized
    Unauthorized = 1,
    /// Message is too long
    MessageTooLong = 2,
    /// Message is empty
    EmptyMessage = 3,
    /// Message not found
    MessageNotFound = 4,
    /// User has reached maximum messages
    TooManyMessages = 5,
}

/// Guestbook message entry
#[contracttype]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Message {
    pub id: u32,
    pub author: Address,
    pub content: String,
    pub timestamp: u64,
}

/// Message signed event
#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MessageSignedEvent {
    pub id: u32,
    pub author: Address,
    pub timestamp: u64,
}

/// Message deleted event
#[contractevent]
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct MessageDeletedEvent {
    pub id: u32,
    pub admin: Address,
}

/// A guestbook contract where users can sign with messages
#[contract]
pub struct Guestbook;

#[contractimpl]
impl Guestbook {
    /// Initialize the guestbook with an admin
    pub fn __constructor(env: Env, admin: Address) {
        admin.require_auth();

        env.storage().instance().set(&DataKey::Admin, &admin);
        env.storage().instance().set(&DataKey::MessageCount, &0u32);
    }

    /// Get the admin address
    pub fn get_admin(env: Env) -> Address {
        env.storage()
            .instance()
            .get(&DataKey::Admin)
            .expect("Admin not set")
    }

    /// Sign the guestbook with a message
    pub fn sign(env: Env, author: Address, message: String) -> Result<u32, Error> {
        author.require_auth();

        // Validate message
        if message.is_empty() {
            return Err(Error::EmptyMessage);
        }
        if message.len() > MAX_MESSAGE_LENGTH {
            return Err(Error::MessageTooLong);
        }

        // Check user message limit
        let user_count: u32 = env
            .storage()
            .instance()
            .get(&DataKey::UserMessageCount(author.clone()))
            .unwrap_or(0);
        if user_count >= MAX_MESSAGES_PER_USER {
            return Err(Error::TooManyMessages);
        }

        // Increment message counter
        let message_id: u32 = env
            .storage()
            .instance()
            .get(&DataKey::MessageCount)
            .unwrap_or(0)
            + 1;
        env.storage()
            .instance()
            .set(&DataKey::MessageCount, &message_id);

        // Create message entry
        let msg = Message {
            id: message_id,
            author: author.clone(),
            content: message,
            timestamp: env.ledger().timestamp(),
        };

        // Store message
        env.storage()
            .instance()
            .set(&DataKey::Message(message_id), &msg);

        // Update user's messages
        let user_key = DataKey::UserMessages(author.clone());
        let mut user_messages: Vec<u32> = env.storage().instance().get(&user_key).unwrap_or(Vec::new(&env));
        user_messages.push_back(message_id);
        env.storage().instance().set(&user_key, &user_messages);

        // Update user message count
        env.storage()
            .instance()
            .set(&DataKey::UserMessageCount(author.clone()), &(user_count + 1));

        // Emit event
        MessageSignedEvent {
            id: message_id,
            author,
            timestamp: msg.timestamp,
        }
        .publish(&env);

        Ok(message_id)
    }

    /// Get a message by ID
    pub fn get_message(env: Env, id: u32) -> Result<Message, Error> {
        env.storage()
            .instance()
            .get(&DataKey::Message(id))
            .ok_or(Error::MessageNotFound)
    }

    /// Get all messages (paginated)
    pub fn get_messages(env: Env, start: u32, limit: u32) -> Vec<Message> {
        let total_messages: u32 = env
            .storage()
            .instance()
            .get(&DataKey::MessageCount)
            .unwrap_or(0);

        let mut messages = Vec::new(&env);
        let end = if start + limit > total_messages {
            total_messages
        } else {
            start + limit
        };

        for id in start..end {
            if let Some(msg) = env.storage().instance().get(&DataKey::Message(id + 1)) {
                messages.push_back(msg);
            }
        }

        messages
    }

    /// Get messages by a specific user
    pub fn get_user_messages(env: Env, user: Address) -> Vec<Message> {
        let user_key = DataKey::UserMessages(user);
        let message_ids: Vec<u32> = env
            .storage()
            .instance()
            .get(&user_key)
            .unwrap_or(Vec::new(&env));

        let mut messages = Vec::new(&env);
        for id in message_ids.iter() {
            if let Some(msg) = env.storage().instance().get(&DataKey::Message(id)) {
                messages.push_back(msg);
            }
        }

        messages
    }

    /// Get total number of messages
    pub fn get_message_count(env: Env) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::MessageCount)
            .unwrap_or(0)
    }

    /// Get number of messages by a user
    pub fn get_user_message_count(env: Env, user: Address) -> u32 {
        env.storage()
            .instance()
            .get(&DataKey::UserMessageCount(user))
            .unwrap_or(0)
    }

    /// Delete a message (admin only)
    pub fn delete_message(env: Env, id: u32) -> Result<(), Error> {
        let admin = Self::get_admin(env.clone());
        admin.require_auth();

        // Check if message exists
        let msg: Message = env
            .storage()
            .instance()
            .get(&DataKey::Message(id))
            .ok_or(Error::MessageNotFound)?;

        // Remove message
        env.storage().instance().remove(&DataKey::Message(id));

        // Update user's message count
        let user_count: u32 = env
            .storage()
            .instance()
            .get(&DataKey::UserMessageCount(msg.author.clone()))
            .unwrap_or(1);
        env.storage()
            .instance()
            .set(&DataKey::UserMessageCount(msg.author), &(user_count - 1));

        // Emit event
        MessageDeletedEvent { id, admin }.publish(&env);

        Ok(())
    }

    /// Get the latest N messages
    pub fn get_latest_messages(env: Env, limit: u32) -> Vec<Message> {
        let total: u32 = Self::get_message_count(env.clone());

        if total == 0 {
            return Vec::new(&env);
        }

        let start = if total > limit { total - limit } else { 0 };
        Self::get_messages(env, start, limit)
    }
}

mod test;
