insert into public.exercises (id, user_id, name, muscle_group, is_preset, hidden, sort_order)
values
  ('11111111-1111-4111-8111-111111010046'::uuid, null, 'Пуловер', 'back', true, false, 5)
on conflict (id) do update set
  name = excluded.name,
  muscle_group = excluded.muscle_group,
  is_preset = excluded.is_preset,
  hidden = excluded.hidden,
  sort_order = excluded.sort_order;

update public.workout_sets
set exercise_id = '11111111-1111-4111-8111-111111010046'::uuid
where date = '2026-12-01'::date
  and exercise_id = '11111111-1111-4111-8111-111111010012'::uuid;
