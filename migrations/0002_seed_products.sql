INSERT INTO products (id, name, price_cents)
VALUES
    (1, 'Keyboard', 7999),
    (2, 'Mouse', 4999),
    (3, 'Monitor', 29999)
ON CONFLICT (id) DO NOTHING;
