CREATE TABLE IF NOT EXISTS __rusql_alchemy_tmp_User (id INTEGER PRIMARY KEY AUTOINCREMENT NOT NULL, name VARCHAR(255) UNIQUE NOT NULL, email VARCHAR(100) UNIQUE NOT NULL, password VARCHAR(255) NOT NULL, created_at VARCHAR(40) DEFAULT current_timestamp NOT NULL, updated_at VARCHAR(40) DEFAULT current_timestamp NOT NULL);
INSERT INTO __rusql_alchemy_tmp_User (id, name, email, password, created_at, updated_at) SELECT id, name, email, password, created_at, updated_at FROM User;
DROP TABLE User;
ALTER TABLE __rusql_alchemy_tmp_User RENAME TO User;