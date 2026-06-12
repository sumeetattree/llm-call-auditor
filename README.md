## Instructions
1. MacOS: `brew install sqlite3`
2. Copy `.env.example` to `.env`
3. Add your sqlite db location to `DATABASE_URL`
4. Install `sqlx-cli`
  ```
  cargo install sqlx-cli --no-default-features --features sqlite
  ```

5. Initialize migrations folder
  ```
    sqlx migrate add init
  ```
