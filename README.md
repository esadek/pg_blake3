# pg_blake3

[BLAKE3](https://github.com/BLAKE3-team/BLAKE3) hashing for PostgreSQL

## Usage

Load the extension:

```sql
CREATE EXTENSION pg_blake3;
```

Hash values:

```sql
SELECT blake3('foobarbaz');
```

## License

[MIT](LICENSE)
