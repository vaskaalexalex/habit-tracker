import { createClient } from 'https://esm.sh/@supabase/supabase-js@2.46.0';
import { corsHeaders, jsonResponse } from '../_shared/cors.ts';

function parseSteps(raw: unknown): number | null {
	if (typeof raw === 'number' && Number.isFinite(raw)) {
		return Math.max(0, Math.round(raw));
	}
	if (typeof raw === 'string') {
		const cleaned = raw.replace(/\s+/g, '').replace(',', '.');
		const num = Number(cleaned);
		if (Number.isFinite(num)) {
			return Math.max(0, Math.round(num));
		}
	}
	return null;
}

function localIsoDate(now: Date, timeZone: string): string {
	try {
		const fmt = new Intl.DateTimeFormat('en-US', {
			timeZone,
			year: 'numeric',
			month: '2-digit',
			day: '2-digit'
		});
		const parts = fmt.formatToParts(now);
		const map: Record<string, string> = {};
		for (const p of parts) {
			if (p.type !== 'literal') map[p.type] = p.value;
		}
		if (map.year && map.month && map.day) {
			return `${map.year}-${map.month}-${map.day}`;
		}
	} catch {}
	return now.toISOString().slice(0, 10);
}

function isIsoDate(val: unknown): val is string {
	return typeof val === 'string' && /^\d{4}-\d{2}-\d{2}$/.test(val);
}

Deno.serve(async (req) => {
	if (req.method === 'OPTIONS') {
		return new Response('ok', { headers: corsHeaders });
	}

	const url = new URL(req.url);
	let body: Record<string, unknown> = {};
	if (req.method === 'POST') {
		try {
			body = (await req.json()) as Record<string, unknown>;
		} catch {
			body = {};
		}
	}

	const token = (
		req.headers.get('x-sync-token') ??
		url.searchParams.get('token') ??
		(typeof body.token === 'string' ? body.token : '')
	).trim();

	if (!token) {
		return jsonResponse({ ok: false, error: 'missing_token' }, 401);
	}

	const rawSteps = body.steps ?? url.searchParams.get('steps');
	const steps = parseSteps(rawSteps);
	if (steps === null) {
		return jsonResponse({ ok: false, error: 'invalid_steps' }, 400);
	}

	const supabaseUrl = Deno.env.get('SUPABASE_URL')!;
	const serviceKey = Deno.env.get('SUPABASE_SERVICE_ROLE_KEY')!;
	const admin = createClient(supabaseUrl, serviceKey);

	const { data: cfg, error: cfgErr } = await admin
		.from('user_step_sync')
		.select('user_id, daily_target, user_timezone')
		.eq('sync_token', token)
		.maybeSingle();

	if (cfgErr) {
		return jsonResponse({ ok: false, error: cfgErr.message }, 500);
	}
	if (!cfg) {
		return jsonResponse({ ok: false, error: 'invalid_token' }, 401);
	}

	const rawDate = body.date ?? url.searchParams.get('date');
	const date = isIsoDate(rawDate)
		? rawDate
		: localIsoDate(new Date(), cfg.user_timezone || 'Europe/Moscow');

	const target = Number(cfg.daily_target) > 0 ? Number(cfg.daily_target) : 8000;
	const nowIso = new Date().toISOString();

	const { error: upsertErr } = await admin
		.from('daily_steps')
		.upsert(
			{
				user_id: cfg.user_id,
				date,
				steps,
				target,
				updated_at: nowIso
			},
			{ onConflict: 'user_id,date' }
		);

	if (upsertErr) {
		return jsonResponse({ ok: false, error: upsertErr.message }, 500);
	}

	const completed = steps >= target;
	if (completed) {
		const { error: habitErr } = await admin
			.from('habit_completions')
			.upsert(
				{
					user_id: cfg.user_id,
					habit_type: 'steps',
					date,
					created_at: nowIso
				},
				{ onConflict: 'user_id,habit_type,date' }
			);
		if (habitErr) {
			return jsonResponse({ ok: false, error: habitErr.message }, 500);
		}
	}

	return jsonResponse({
		ok: true,
		date,
		steps,
		target,
		completed
	});
});
