alter type public.habit_type add value if not exists 'steps';

create table if not exists public.daily_steps (
  id uuid primary key default gen_random_uuid(),
  user_id uuid not null references auth.users(id) on delete cascade,
  date date not null,
  steps integer not null default 0 check (steps >= 0),
  target integer not null default 8000 check (target > 0),
  updated_at timestamptz not null default now(),
  unique (user_id, date)
);

create index if not exists daily_steps_user_date_idx
  on public.daily_steps (user_id, date desc);

create table if not exists public.user_step_sync (
  user_id uuid primary key references auth.users(id) on delete cascade,
  sync_token text not null unique default encode(extensions.gen_random_bytes(24), 'hex'),
  daily_target integer not null default 8000 check (daily_target > 0),
  user_timezone text not null default 'Europe/Moscow',
  updated_at timestamptz not null default now()
);

alter table public.daily_steps enable row level security;
alter table public.user_step_sync enable row level security;

drop policy if exists daily_steps_owner on public.daily_steps;
create policy daily_steps_owner on public.daily_steps
  for all using (auth.uid() = user_id) with check (auth.uid() = user_id);

drop policy if exists user_step_sync_owner on public.user_step_sync;
create policy user_step_sync_owner on public.user_step_sync
  for all using (auth.uid() = user_id) with check (auth.uid() = user_id);

grant select, insert, update, delete on table public.daily_steps to authenticated, service_role;
grant select, insert, update, delete on table public.user_step_sync to authenticated, service_role;

create or replace function public.get_or_create_step_sync(p_timezone text default null)
returns public.user_step_sync
language plpgsql
security invoker
set search_path = public, extensions
as $$
declare
  v_uid uuid := auth.uid();
  v_row public.user_step_sync;
begin
  if v_uid is null then
    raise exception 'unauthorized';
  end if;

  insert into public.user_step_sync (user_id, user_timezone)
  values (v_uid, coalesce(nullif(trim(p_timezone), ''), 'Europe/Moscow'))
  on conflict (user_id) do update
    set user_timezone = coalesce(nullif(trim(p_timezone), ''), public.user_step_sync.user_timezone),
        updated_at = now()
  returning * into v_row;

  return v_row;
end;
$$;

revoke all on function public.get_or_create_step_sync(text) from public, anon;
grant execute on function public.get_or_create_step_sync(text) to authenticated;
