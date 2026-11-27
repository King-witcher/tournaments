// Gera backend/schema/: o schema que as migrations deixam, para ler, um arquivo
// por tabela (colunas e comentários, constraints, índices, as funções de
// trigger só dela e os triggers) e _functions.sql com as funções usadas por
// mais de uma tabela ou chamadas por outras funções.
// Uso, em backend/: bun scripts/schema.ts [--check]
//
// Rode depois de criar uma migration e faça commit de schema/ junto; a CI roda
// com --check, que só compara e falha se algo mudou. Nunca edite schema/ à
// mão: a fonte é migrations/, e schema/ não cria banco nenhum.
//
// O banco é novo a cada vez, só com as migrations, como no sqlx-prepare.ts:
// `_sqlx_test_<banco>_schema`, com o prefixo que o pg_hba.conf do README libera.
// Fica até a próxima vez (o drop custaria mais um checkpoint).
//
// Só o que entrou por `comment on` aparece aqui; o porquê de cada regra
// continua no comentário da migration que a criou.

import { SQL } from "bun";
import { existsSync, mkdirSync, readdirSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { join } from "node:path";

const root = join(import.meta.dir, "..");
const outDir = join(root, "schema");
const check = process.argv.includes("--check");

const url = new URL(process.env.DATABASE_URL ?? "postgres://telefrag@localhost:5432/telefrag");
const fresh = `_sqlx_test_${url.pathname.slice(1).replace(/^_sqlx_test_/, "")}_schema`;
const admin = new SQL(url.href);
// Logo depois de uma migração, o autovacuum (do superusuário, que o `with
// (force)` não derruba) pode estar no banco: espera e tenta de novo.
for (let attempt = 1; ; attempt++) {
  try {
    await admin.unsafe(`drop database if exists "${fresh}" with (force)`);
    break;
  } catch (e) {
    if (attempt === 10) throw e;
    await Bun.sleep(1000);
  }
}
await admin.unsafe(`create database "${fresh}"`);
await admin.close();
url.pathname = `/${fresh}`;

const migrate = Bun.spawn(["cargo", "run", "-q", "-p", "migrate"], {
  cwd: root,
  env: { ...process.env, DATABASE_URL: url.href },
  stdio: ["inherit", "inherit", "inherit"],
});
if ((await migrate.exited) !== 0) {
  console.error("[schema] as migrations falharam");
  process.exit(1);
}

type Column = {
  table: string;
  name: string;
  type: string;
  not_null: boolean;
  identity: string;
  generated: string;
  default_expr: string | null;
  comment: string | null;
};
type Constraint = { table: string; name: string; def: string; comment: string | null };
type Index = { table: string; name: string; def: string; comment: string | null };
type Trigger = { table: string; name: string; def: string; function_oid: string; comment: string | null };
type Fn = { oid: string; name: string; def: string; comment: string | null };

const db = new SQL(url.href);
const files = new Map<string, string>();
try {
  await db.begin(async (tx) => {
    // Sem o "public." nas definições: tudo do projeto está nesse schema.
    await tx`set local search_path = public`;

    // O que o script não sabe escrever faz ele falhar, para nada sumir calado.
    const unknown = await tx`
      select c.relkind::text || ' ' || c.relname as what from pg_class c
      where c.relnamespace = 'public'::regnamespace
        and c.relkind not in ('r', 'i', 'S')
      union all
      select 'sequence ' || s.relname from pg_class s
      where s.relnamespace = 'public'::regnamespace and s.relkind = 'S'
        and not exists (select 1 from pg_depend d
                        where d.objid = s.oid and d.deptype = 'i')
      union all
      select 'type ' || t.typname from pg_type t
      where t.typnamespace = 'public'::regnamespace and t.typtype in ('c', 'd', 'e', 'r', 'm')
        and not exists (select 1 from pg_class c where c.reltype = t.oid)
      union all
      select 'policy ' || polname from pg_policy
      order by 1`;
    if (unknown.length) {
      throw new Error(
        `objetos que o script não escreve: ${unknown.map((r: { what: string }) => r.what).join(", ")}`,
      );
    }

    const tables: { name: string; comment: string | null }[] = await tx`
      select c.relname as name, obj_description(c.oid, 'pg_class') as comment
      from pg_class c
      where c.relnamespace = 'public'::regnamespace and c.relkind = 'r'
        and c.relname <> '_sqlx_migrations'
      order by c.relname collate "C"`;

    const columns: Column[] = await tx`
      select c.relname as table, a.attname as name,
             format_type(a.atttypid, a.atttypmod) as type, a.attnotnull as not_null,
             a.attidentity as identity, a.attgenerated as generated,
             pg_get_expr(d.adbin, d.adrelid, true) as default_expr,
             col_description(a.attrelid, a.attnum) as comment
      from pg_attribute a
      join pg_class c on c.oid = a.attrelid
      left join pg_attrdef d on d.adrelid = a.attrelid and d.adnum = a.attnum
      where c.relnamespace = 'public'::regnamespace and c.relkind = 'r'
        and a.attnum > 0 and not a.attisdropped
      order by c.relname collate "C", a.attnum`;

    // A chave primária, os unique, as FKs e os checks, nessa ordem; o not null
    // fica na coluna e o constraint trigger, entre os triggers.
    const constraints: Constraint[] = await tx`
      select c.relname as table, k.conname as name, pg_get_constraintdef(k.oid, true) as def,
             obj_description(k.oid, 'pg_constraint') as comment
      from pg_constraint k
      join pg_class c on c.oid = k.conrelid
      where c.relnamespace = 'public'::regnamespace and k.contype in ('p', 'u', 'f', 'c', 'x')
      order by c.relname collate "C",
               array_position(array['p', 'u', 'x', 'f', 'c']::"char"[], k.contype),
               k.conname collate "C"`;

    const indexes: Index[] = await tx`
      select c.relname as table, ic.relname as name, pg_get_indexdef(i.indexrelid) as def,
             obj_description(i.indexrelid, 'pg_class') as comment
      from pg_index i
      join pg_class ic on ic.oid = i.indexrelid
      join pg_class c on c.oid = i.indrelid
      where c.relnamespace = 'public'::regnamespace
        and not exists (select 1 from pg_constraint k
                        where k.conrelid = i.indrelid and k.conindid = i.indexrelid
                          and k.contype in ('p', 'u', 'x'))
      order by c.relname collate "C", ic.relname collate "C"`;

    const triggers: Trigger[] = await tx`
      select c.relname as table, t.tgname as name, pg_get_triggerdef(t.oid, true) as def,
             t.tgfoid::text as function_oid, obj_description(t.oid, 'pg_trigger') as comment
      from pg_trigger t
      join pg_class c on c.oid = t.tgrelid
      where c.relnamespace = 'public'::regnamespace and not t.tgisinternal
      order by c.relname collate "C", t.tgname collate "C"`;

    const functions: Fn[] = await tx`
      select p.oid::text as oid, p.proname as name, pg_get_functiondef(p.oid) as def,
             obj_description(p.oid, 'pg_proc') as comment
      from pg_proc p
      where p.pronamespace = 'public'::regnamespace and p.prokind in ('f', 'p')
        and not exists (select 1 from pg_depend d
                        where d.classid = 'pg_proc'::regclass and d.objid = p.oid
                          and d.deptype = 'e')
      order by p.proname collate "C", pg_get_function_identity_arguments(p.oid) collate "C"`;

    // Tabelas que usam cada função: pelos triggers e pelos checks e defaults.
    const uses: { function_oid: string; table: string }[] = await tx`
      select distinct t.tgfoid::text as function_oid, c.relname as table
      from pg_trigger t join pg_class c on c.oid = t.tgrelid
      where c.relnamespace = 'public'::regnamespace and not t.tgisinternal
      union
      select distinct d.refobjid::text, c.relname
      from pg_depend d
      join pg_constraint k on d.classid = 'pg_constraint'::regclass and k.oid = d.objid
      join pg_class c on c.oid = k.conrelid
      where d.refclassid = 'pg_proc'::regclass and c.relnamespace = 'public'::regnamespace
      union
      select distinct d.refobjid::text, c.relname
      from pg_depend d
      join pg_attrdef a on d.classid = 'pg_attrdef'::regclass and a.oid = d.objid
      join pg_class c on c.oid = a.adrelid
      where d.refclassid = 'pg_proc'::regclass and c.relnamespace = 'public'::regnamespace`;
    const tablesOf = new Map<string, Set<string>>();
    for (const u of uses) {
      const set = tablesOf.get(u.function_oid) ?? new Set();
      set.add(u.table);
      tablesOf.set(u.function_oid, set);
    }
    const home = (f: Fn) => {
      const set = tablesOf.get(f.oid);
      return set?.size === 1 ? [...set][0] : undefined;
    };

    const header =
      "-- Gerado por scripts/schema.ts a partir das migrations: não edite (a fonte é migrations/).\n";
    const lf = (s: string) => s.replaceAll("\r\n", "\n");
    const comment = (text: string | null, indent = "") =>
      text
        ? `${lf(text)
            .split("\n")
            .map((l) => `${indent}-- ${l}`.trimEnd())
            .join("\n")}\n`
        : "";
    // pg_get_indexdef e pg_get_functiondef põem o schema mesmo com o
    // search_path nele; só na primeira linha, onde está o nome.
    const unqualified = (def: string) => {
      const [first, ...rest] = lf(def).split("\n");
      return [first.replace(/ (ON|FUNCTION|PROCEDURE) public\./, " $1 "), ...rest].join("\n");
    };
    const fnText = (f: Fn) => `${comment(f.comment)}${unqualified(f.def).trimEnd()};\n`;

    for (const table of tables) {
      const lines: string[] = [];
      for (const c of columns.filter((c) => c.table === table.name)) {
        let line = `${c.name} ${c.type}`;
        if (c.identity === "a") line += " generated always as identity";
        else if (c.identity === "d") line += " generated by default as identity";
        else if (c.generated === "s") line += ` generated always as (${c.default_expr}) stored`;
        else if (c.generated === "v") line += ` generated always as (${c.default_expr}) virtual`;
        else if (c.default_expr !== null) line += ` default ${c.default_expr}`;
        if (c.not_null) line += " not null";
        lines.push(`${comment(c.comment, "    ")}    ${line}`);
      }
      for (const k of constraints.filter((k) => k.table === table.name)) {
        const def = lf(k.def).replaceAll("\n", "\n    ");
        lines.push(`${comment(k.comment, "    ")}    constraint ${k.name} ${def}`);
      }
      const parts = [`${header}\n${comment(table.comment)}create table ${table.name} (\n${lines.join(",\n")}\n);\n`];

      // Índices, triggers e as funções de trigger só desta tabela, nessa ordem.
      const own = indexes.filter((i) => i.table === table.name);
      if (own.length) parts.push(own.map((i) => `${comment(i.comment)}${unqualified(i.def)};\n`).join(""));
      const trg = triggers.filter((t) => t.table === table.name);
      if (trg.length) parts.push(trg.map((t) => `${comment(t.comment)}${lf(t.def)};\n`).join(""));
      const fns = functions.filter((f) => home(f) === table.name);
      if (fns.length) parts.push(fns.map(fnText).join("\n"));
      files.set(`${table.name}.sql`, parts.join("\n"));
    }

    const shared = functions.filter((f) => home(f) === undefined);
    files.set(
      "_functions.sql",
      `${header}-- Funções usadas por mais de uma tabela ou chamadas por outras funções.\n\n${shared.map(fnText).join("\n")}`,
    );
  });
} finally {
  await db.close();
}

if (check) {
  const current = existsSync(outDir) ? readdirSync(outDir).filter((f) => f.endsWith(".sql")) : [];
  const differ = [
    ...[...files].filter(([f, text]) => !current.includes(f) || readFileSync(join(outDir, f), "utf8") !== text).map(([f]) => f),
    ...current.filter((f) => !files.has(f)),
  ].sort();
  if (differ.length) {
    console.error(`[schema] desatualizado (${differ.join(", ")}): rode 'bun scripts/schema.ts' em backend/ e faça commit`);
    process.exit(1);
  }
  console.log(`[schema] em dia (${files.size} arquivos)`);
} else {
  rmSync(outDir, { recursive: true, force: true });
  mkdirSync(outDir);
  for (const [f, text] of files) writeFileSync(join(outDir, f), text);
  console.log(`[schema] ${files.size} arquivos em schema/`);
}
