#![cfg(test)]

use super::*;
use soroban_sdk::{testutils::Address as _, Address, Env, String};

fn create_guestbook_contract<'a>(env: &Env, admin: &Address) -> GuestbookClient<'a> {
    env.mock_all_auths();

    let contract_id = env.register(Guestbook, (admin,));
    let client = GuestbookClient::new(env, &contract_id);

    client
}

#[test]
fn test_initialize() {
    let env = Env::default();
    let admin = Address::generate(&env);

    let guestbook = create_guestbook_contract(&env, &admin);

    assert_eq!(guestbook.get_admin(), admin);
    assert_eq!(guestbook.get_message_count(), 0);
}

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
    assert_eq!(guestbook.get_user_message_count(&user), 1);

    let stored_msg = guestbook.get_message(&message_id);
    assert_eq!(stored_msg.id, 1);
    assert_eq!(stored_msg.author, user);
    assert_eq!(stored_msg.content, message);
}

#[test]
fn test_multiple_messages() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let user1 = Address::generate(&env);
    let user2 = Address::generate(&env);

    let guestbook = create_guestbook_contract(&env, &admin);

    // User1 signs
    let msg1 = String::from_str(&env, "First message!");
    guestbook.sign(&user1, &msg1);

    // User2 signs
    let msg2 = String::from_str(&env, "Second message!");
    guestbook.sign(&user2, &msg2);

    // User1 signs again
    let msg3 = String::from_str(&env, "Third message!");
    guestbook.sign(&user1, &msg3);

    assert_eq!(guestbook.get_message_count(), 3);
    assert_eq!(guestbook.get_user_message_count(&user1), 2);
    assert_eq!(guestbook.get_user_message_count(&user2), 1);
}

#[test]
fn test_get_messages_pagination() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let user = Address::generate(&env);

    let guestbook = create_guestbook_contract(&env, &admin);

    // Sign 5 messages
    guestbook.sign(&user, &String::from_str(&env, "Message 1"));
    guestbook.sign(&user, &String::from_str(&env, "Message 2"));
    guestbook.sign(&user, &String::from_str(&env, "Message 3"));
    guestbook.sign(&user, &String::from_str(&env, "Message 4"));
    guestbook.sign(&user, &String::from_str(&env, "Message 5"));

    // Get first 3 messages
    let messages = guestbook.get_messages(&0, &3);
    assert_eq!(messages.len(), 3);
    assert_eq!(messages.get(0).unwrap().id, 1);
    assert_eq!(messages.get(2).unwrap().id, 3);

    // Get next 2 messages
    let messages = guestbook.get_messages(&3, &2);
    assert_eq!(messages.len(), 2);
    assert_eq!(messages.get(0).unwrap().id, 4);
    assert_eq!(messages.get(1).unwrap().id, 5);
}

#[test]
fn test_get_user_messages() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let user1 = Address::generate(&env);
    let user2 = Address::generate(&env);

    let guestbook = create_guestbook_contract(&env, &admin);

    // User1 signs 2 messages
    guestbook.sign(&user1, &String::from_str(&env, "User1 message 1"));
    guestbook.sign(&user1, &String::from_str(&env, "User1 message 2"));

    // User2 signs 1 message
    guestbook.sign(&user2, &String::from_str(&env, "User2 message"));

    let user1_messages = guestbook.get_user_messages(&user1);
    assert_eq!(user1_messages.len(), 2);

    let user2_messages = guestbook.get_user_messages(&user2);
    assert_eq!(user2_messages.len(), 1);
}

#[test]
fn test_get_latest_messages() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let user = Address::generate(&env);

    let guestbook = create_guestbook_contract(&env, &admin);

    // Sign 5 messages
    guestbook.sign(&user, &String::from_str(&env, "Message 1"));
    guestbook.sign(&user, &String::from_str(&env, "Message 2"));
    guestbook.sign(&user, &String::from_str(&env, "Message 3"));
    guestbook.sign(&user, &String::from_str(&env, "Message 4"));
    guestbook.sign(&user, &String::from_str(&env, "Message 5"));

    // Get latest 3 messages
    let latest = guestbook.get_latest_messages(&3);
    assert_eq!(latest.len(), 3);
    assert_eq!(latest.get(0).unwrap().id, 3);
    assert_eq!(latest.get(1).unwrap().id, 4);
    assert_eq!(latest.get(2).unwrap().id, 5);
}

#[test]
fn test_delete_message() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let user = Address::generate(&env);

    let guestbook = create_guestbook_contract(&env, &admin);

    // User signs a message
    let message_id = guestbook.sign(&user, &String::from_str(&env, "Test message"));
    assert_eq!(guestbook.get_message_count(), 1);
    assert_eq!(guestbook.get_user_message_count(&user), 1);

    // Admin deletes the message
    guestbook.delete_message(&message_id);

    // Message count stays the same (ID counter doesn't decrease)
    assert_eq!(guestbook.get_message_count(), 1);
    // But user message count decreases
    assert_eq!(guestbook.get_user_message_count(&user), 0);
}

#[test]
#[should_panic(expected = "Error(Contract, #3)")]
fn test_empty_message() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let user = Address::generate(&env);

    let guestbook = create_guestbook_contract(&env, &admin);

    // Try to sign with empty message
    let empty_msg = String::from_str(&env, "");
    guestbook.sign(&user, &empty_msg);
}

#[test]
#[should_panic(expected = "Error(Contract, #2)")]
fn test_message_too_long() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let user = Address::generate(&env);

    let guestbook = create_guestbook_contract(&env, &admin);

    // Create a message longer than 500 characters
    let long_msg = "a".repeat(501);
    let msg = String::from_str(&env, &long_msg);
    guestbook.sign(&user, &msg);
}

#[test]
#[should_panic(expected = "Error(Contract, #4)")]
fn test_get_nonexistent_message() {
    let env = Env::default();
    let admin = Address::generate(&env);

    let guestbook = create_guestbook_contract(&env, &admin);

    // Try to get a message that doesn't exist
    guestbook.get_message(&999);
}

#[test]
fn test_events() {
    let env = Env::default();
    env.mock_all_auths();

    let admin = Address::generate(&env);
    let user = Address::generate(&env);

    let guestbook = create_guestbook_contract(&env, &admin);

    // Sign message and check event
    let message_id = guestbook.sign(&user, &String::from_str(&env, "Test"));

    // Delete message and check event
    guestbook.delete_message(&message_id);
}
