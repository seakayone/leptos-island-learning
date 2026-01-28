use leptos::prelude::ServerFnError;

use crate::tags::Tag;
use crate::todo::Todo;
use std::sync::LazyLock;

static TODOS: LazyLock<Vec<Todo>> = LazyLock::new(|| {
    vec![
        Todo {
            id: 1,
            name: "Learn Rust".to_string(),
            done: true,
            tag_ids: vec![1, 2],
        },
        Todo {
            id: 2,
            name: "Build a Leptos app".to_string(),
            done: false,
            tag_ids: vec![2, 3, 4],
        },
        Todo {
            id: 3,
            name: "Deploy to production".to_string(),
            done: false,
            tag_ids: vec![5],
        },
        Todo {
            id: 4,
            name: "Write tests".to_string(),
            done: false,
            tag_ids: vec![1],
        },
    ]
});

static TAGS: LazyLock<Vec<Tag>> = LazyLock::new(|| {
    vec![
        Tag {
            id: 1,
            tag: "rust".to_string(),
        },
        Tag {
            id: 2,
            tag: "leptos".to_string(),
        },
        Tag {
            id: 3,
            tag: "wasm".to_string(),
        },
        Tag {
            id: 4,
            tag: "frontend".to_string(),
        },
        Tag {
            id: 5,
            tag: "backend".to_string(),
        },
    ]
});

pub async fn find_todo_by_id(id: i32) -> Option<Todo> {
    TODOS.iter().find(|t| t.id == id).cloned()
}

pub async fn find_tag_by_id(id: i32) -> Option<Tag> {
    TAGS.iter().find(|t| t.id == id).cloned()
}

pub async fn find_all_tags() -> Vec<Tag> {
    TAGS.clone()
}

pub async fn find_tags_by_todo_id(todo_id: i32) -> Vec<Tag> {
    let Some(todo) = find_todo_by_id(todo_id).await else {
        return vec![];
    };

    let mut tags = Vec::new();
    for tag_id in todo.tag_ids {
        if let Some(tag) = find_tag_by_id(tag_id).await {
            tags.push(tag);
        }
    }
    tags
}

pub async fn find_todos_by_search_term(
    search_term: String,
    done_filter: Option<bool>,
    tag_ids: Vec<i32>,
) -> Result<Vec<Todo>, ServerFnError> {
    let search_lower = search_term.to_lowercase();
    Ok(TODOS
        .iter()
        .filter(|t| t.name.to_lowercase().contains(&search_lower))
        .filter(|t| match done_filter {
            Some(done) => t.done == done,
            None => true,
        })
        .filter(|t| {
            if tag_ids.is_empty() {
                return true;
            }
            tag_ids.iter().any(|tag_id| t.tag_ids.contains(tag_id))
        })
        .cloned()
        .collect())
}
