-- 0107_assistant_context (down).
ALTER TABLE accounts DROP CONSTRAINT IF EXISTS accounts_assistant_context_size,
    DROP CONSTRAINT IF EXISTS accounts_assistant_context_object,
    DROP COLUMN IF EXISTS assistant_context_at,
    DROP COLUMN IF EXISTS assistant_context;
