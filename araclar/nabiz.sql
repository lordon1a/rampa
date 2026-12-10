-- Rampa anonim canlı kullanıcı sayacı (src/nabiz.rs). Supabase SQL Editor'da bir kez çalıştırılır.
-- Tabloda yalnız rastgele oturum numarası (Rampa her açılışta bellekte üretir) ve son sinyal zamanı var; IP, ad,
-- sürüm yok. Tabloya doğrudan erişim kapalı (RLS açık, politika yok, yetki geri alındı). Dışarıdan yalnız iki fonksiyon
-- çağrılabilir: rampa_nabiz (sinyal ver, toplamı al) ve rampa_canli (yalnız toplam).
create table if not exists public.rampa_nabiz (
  oturum uuid primary key,
  son timestamptz not null default now()
);
alter table public.rampa_nabiz enable row level security;
revoke all on public.rampa_nabiz from anon, authenticated;

create or replace function public.rampa_canli() returns integer
language sql stable security definer set search_path = public as $$
  select count(*)::integer from public.rampa_nabiz where son > now() - interval '150 seconds';
$$;

create or replace function public.rampa_nabiz(o uuid) returns integer
language plpgsql security definer set search_path = public as $$
begin
  insert into public.rampa_nabiz (oturum, son) values (o, now())
    on conflict (oturum) do update set son = now();
  -- eskiler ara ara silinir (her çağrıda değil)
  if random() < 0.05 then
    delete from public.rampa_nabiz where son < now() - interval '10 minutes';
  end if;
  return public.rampa_canli();
end $$;

revoke all on function public.rampa_canli() from public;
revoke all on function public.rampa_nabiz(uuid) from public;
grant execute on function public.rampa_canli() to anon;
grant execute on function public.rampa_nabiz(uuid) to anon;
