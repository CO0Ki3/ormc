/** Calls every query with every combination of arguments, and prints the SQL that Drizzle sends. */
import { db } from '#db';
import * as repository from './queries/repository.ts';
import * as search from './queries/search.ts';
import * as shapes from './queries/shapes.ts';
import * as state from './queries/state.ts';
import { sent } from './sent.ts';

const texts = [undefined, null, '', 'a'];
const status = [undefined, 'placed', 'paid', 'shipped', 'cancelled'];

/** What a parameter with this name can be. */
const values: Record<string, unknown[]> = {
  name: texts,
  email: texts,
  search: texts,
  sku: texts,
  note: texts,
  status,
  filter: combinations([texts, status]).map(([name, status]) => ({ name, status })),
  active: [undefined, true, false],
  hidden: [undefined, true, false],
  includeDeleted: [undefined, true, false],
  withLines: [undefined, true, false],
  withNote: [true, false],
  soft: [true, false],
  id: [1],
  newName: ['a'],
  ids: [[], [1], [1, 2]],
  texts: [[], ['a'], ['a', 'b']],
  minimum: [undefined, 0, 1],
  from: [undefined, 0, 1],
  to: [undefined, 0, 1],
  stars: [undefined, 1],
  cursor: [undefined, null, 1],
  page: [undefined, 1, 2],
  size: [undefined, 10],
  rows: [1, 10],
  limit: [undefined, 0, 10],
  sort: [undefined, 'name', 'date'],
  direction: [undefined, 'asc', 'desc'],
};

function combinations(all: unknown[][]): unknown[][] {
  return all.reduce<unknown[][]>((lists, next) => lists.flatMap((list) => next.map((value) => [...list, value])), [[]]);
}

/** Every list of arguments for the parameters, whose names the code of the function has. */
function argumentsOf(code: string): unknown[][] {
  const list = code.slice(code.indexOf('(') + 1, code.search(/\) (=>|\{)/));
  const names = list.split(',').map((part) => part.split('=')[0].replace(/[{}\s]/g, '')).filter(Boolean);
  const all = combinations(
    names.map((name) => {
      if (!(name in values)) throw new Error(`no values for ${name}`);
      return values[name];
    }),
  );
  // `({ from, to })` is one argument.
  return list.startsWith('{') ? all.map((list) => [Object.fromEntries(names.map((name, i) => [name, list[i]]))]) : all;
}

async function call(title: string, query: (...args: unknown[]) => unknown) {
  const all = new Set<string>();
  let problem: unknown;
  for (const list of argumentsOf(query.toString())) {
    sent.length = 0;
    try {
      await query(...list);
    } catch (error) {
      problem = error;
    }
    sent.forEach((sql) => all.add(sql));
  }
  if (all.size === 0) throw new Error(`${title} sent nothing`, { cause: problem });
  console.log(`-- ${title}`);
  [...all].sort().forEach((sql) => console.log(sql));
}

async function callAll(module: string, functions: object) {
  const entries = Object.entries(functions).sort(([a], [b]) => (a < b ? -1 : 1));
  for (const [name, value] of entries) {
    if (typeof value === 'function') await call(`${module}.${name}`, value as never);
  }
}

const database = process.argv[2];
await callAll('shapes', shapes);
await callAll('search', search);
await callAll('state', state);
const orders = new repository.OrderRepository(db);
for (const name of ['findOne', 'newestOf', 'search'] as const) {
  const method = orders[name] as (...args: unknown[]) => unknown;
  await call(`OrderRepository.${name}`, Object.assign(method.bind(orders), { toString: () => method.toString() }));
}
await callAll('only', await import(`./${database}/only.ts`));
