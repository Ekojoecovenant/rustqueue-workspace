-- Add migration script here
CREATE TABLE jobs (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid (),
    job_type VARCHAR NOT NULL,
    status VARCHAR NOT NULL DEFAULT 'pending',
    payload JSONB NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT now()
)