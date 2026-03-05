use rusqlite::{Connection, Result};

pub struct Library {
    connection: Connection,
}

impl Library {
    pub fn new(path: &str) -> Result<Library> {
        let connection: Connection = Connection::open(path)?;
        
        Ok(Library{ connection })
    }

    pub fn new_in_memory() -> Result<Library> {
        let connection: Connection = Connection::open_in_memory()?;
        connection.execute(
        "CREATE TABLE books (
            id                  INTEGER PRIMARY KEY,
            title               TEXT,
            subtitle            TEXT,
            pages               INTEGER,
            edition             INTEGER,
            isbn13              TEXT,
            isbn10              TEXT,
            publisher_id        INTEGER,
            published_date      INTEGER,
            published_location  INTEGER
            )",
        (),
        )?;
        Ok(Library{ connection })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_new() {
        let path = "test.db";
        assert!(Library::new(path).is_ok())
    }

    #[test]
    fn test_new_in_memory() {
        assert!(Library::new_in_memory().is_ok())
    }
}