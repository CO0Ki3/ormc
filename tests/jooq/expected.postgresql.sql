-- Search.alias
select "o"."id", "o"."status" as "s" from "orders" as "o" where "o"."id" = ?
-- Search.all
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders"
-- Search.andInAnd
select "orders"."id" from "orders" where (("orders"."id" = ? and "orders"."id" = ? and "orders"."id" = ?) or "orders"."id" = ?)
-- Search.booleanField
select "customers"."id" from "customers" where ("customers"."active" = ? and "customers"."active" = true and "customers"."active")
-- Search.byId
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where "orders"."id" = ?
-- Search.counted
select count(*) from "orders" where "orders"."status" = ?
-- Search.countedQuery
select count(*) as "c" from (select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where "orders"."status" = ?) as "t" ("v0", "v1", "v2", "v3", "v4")
-- Search.distinct
select distinct "orders"."status" from "orders"
-- Search.dslFetch
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where "orders"."id" = ?
-- Search.exists
select exists (select 1 as "one" from "orders" where "orders"."id" = ?)
-- Search.existsInWhere
select "customers"."id" from "customers" where exists (select 1 as "one" from "orders" where "orders"."buyer_id" = "customers"."id")
-- Search.existsQuery
select exists (select 1 as "one" from "orders" where "orders"."id" = ?)
-- Search.fetchOneOfTable
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where "orders"."id" = ?
-- Search.grouped
select "orders"."status", count(*), sum("orders"."total") as "total" from "orders" group by "orders"."status" having count(*) > ? order by total desc
-- Search.inQuery
select "customers"."id" from "customers" where "customers"."id" in (select "orders"."buyer_id" from "orders")
-- Search.joined
select "orders"."id", "customers"."name" from "orders" join "customers" on "customers"."id" = "orders"."buyer_id" left outer join "order_lines" on ("order_lines"."order_id" = "orders"."id" and "order_lines"."quantity" > ?) where "customers"."name" like ?
-- Search.limitOnly
select "orders"."id" from "orders" fetch next ? rows only
-- Search.listOfConditions
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders"
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where "orders"."buyer_id" = ?
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where "orders"."status" = ?
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where ("orders"."status" = ? and "orders"."buyer_id" = ?)
-- Search.locked
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where "orders"."id" = ? for update
-- Search.names
select id, "o"."status" from orders o where (id = ? and (total > ?))
-- Search.nullValue
select "orders"."id" from "orders" where "orders"."status" = ?
-- Search.operators
select "orders"."id" from "orders" where ("orders"."id" in (?) and "orders"."id" not in (?, ?) and "orders"."id" between ? and ? and "orders"."id" >= ? and "orders"."id" <= ? and "orders"."status" is null and "orders"."status" like (('%' || replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_')) || '%') escape '!' and "orders"."status" like (replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_') || '%') escape '!' and "orders"."status" ilike ? and "orders"."status" ilike (('%' || replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_')) || '%') escape '!' and lower("orders"."status") = lower(?) and not ("orders"."status" = ?))
select "orders"."id" from "orders" where ("orders"."id" in (?, ?) and "orders"."id" not in (?, ?) and "orders"."id" between ? and ? and "orders"."id" >= ? and "orders"."id" <= ? and "orders"."status" is null and "orders"."status" like (('%' || replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_')) || '%') escape '!' and "orders"."status" like (replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_') || '%') escape '!' and "orders"."status" ilike ? and "orders"."status" ilike (('%' || replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_')) || '%') escape '!' and lower("orders"."status") = lower(?) and not ("orders"."status" = ?))
select "orders"."id" from "orders" where (false and "orders"."id" not in (?, ?) and "orders"."id" between ? and ? and "orders"."id" >= ? and "orders"."id" <= ? and "orders"."status" is null and "orders"."status" like (('%' || replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_')) || '%') escape '!' and "orders"."status" like (replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_') || '%') escape '!' and "orders"."status" ilike ? and "orders"."status" ilike (('%' || replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_')) || '%') escape '!' and lower("orders"."status") = lower(?) and not ("orders"."status" = ?))
-- Search.optional
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders"
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where "orders"."buyer_id" = ?
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where "orders"."status" = ?
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where ("orders"."status" = ? and "orders"."buyer_id" = ?)
-- Search.orInAnd
select "orders"."id" from "orders" where (("orders"."id" = ? or "orders"."id" = ?) and "orders"."status" <> ? and ("orders"."id" is not null or "orders"."id" < ?))
-- Search.plain
select * from orders where id = ?
-- Search.selectAll
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders"
-- Search.selectCount
select count(*) from "orders"
-- Search.skipLocked
select "orders"."id" from "orders" fetch next ? rows only for update skip locked
-- Search.some
select "orders"."id", "orders"."status" from "orders" where "orders"."id" > ? order by "orders"."id" desc, "orders"."status" offset ? rows fetch next ? rows only
-- Search.trueFirst
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where (true and "orders"."status" = ?)
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where true
-- Writes.batch
delete from "orders" where "orders"."id" = 1
delete from "orders" where "orders"."id" = 2
-- Writes.delete
delete from "orders" where "orders"."id" = ?
-- Writes.deleteAll
delete from "orders"
-- Writes.executeInsert
insert into "orders" ("status") values (?)
-- Writes.ignore
insert into "customers" ("id", "name") values (?, ?) on conflict do nothing
-- Writes.ignoreOnKey
insert into "customers" ("id") values (?) on conflict do nothing
-- Writes.inTransaction
delete from "orders" where "orders"."id" = ?
-- Writes.insertColumns
insert into "orders" ("buyer_id", "status") values (?, ?), (?, ?)
-- Writes.insertReturning
insert into "orders" ("buyer_id") values (?) returning "orders"."id"
-- Writes.insertReturningAll
insert into "orders" ("buyer_id") values (?) returning "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at"
-- Writes.insertSelect
insert into "customers" ("name") select "orders"."status" from "orders"
-- Writes.insertSet
insert into "orders" ("buyer_id", "status") values (?, ?)
-- Writes.insertValues
insert into "orders" ("buyer_id", "status") values (?, ?)
-- Writes.store
insert into "orders" ("buyer_id", "status") values (?, ?) returning "orders"."id"
-- Writes.text
delete from orders where id = ?
update orders set status = ? where id = "orders"."id"
-- Writes.update
update "orders" set "status" = ?, "total" = ("orders"."total" + ?) where "orders"."id" = ?
-- Writes.updateNull
update "orders" set "placed_at" = cast(? as timestamp(6)) where "orders"."id" = ?
-- Writes.upsert
insert into "customers" ("id", "name") values (?, ?) on conflict ("id") do update set "name" = ?
-- Writes.upsertOnKey
insert into "customers" ("id") values (?) on conflict ("id") do update set "name" = ?
-- Selects.built
select "orders"."id", "orders"."status" from "orders" join "customers" on "customers"."id" = "orders"."buyer_id" where ("customers"."id" = ? and "customers"."active" = ?) order by "orders"."id" desc offset ? rows fetch next ? rows only
select "orders"."id", "orders"."status" from "orders" join "customers" on "customers"."id" = "orders"."buyer_id" where ("orders"."status" = ? and "customers"."id" = ? and "customers"."active" = ?) order by "orders"."id" desc offset ? rows fetch next ? rows only
select "orders"."id", "orders"."status" from "orders" order by "orders"."id" desc offset ? rows fetch next ? rows only
select "orders"."id", "orders"."status" from "orders" where "orders"."status" = ? order by "orders"."id" desc offset ? rows fetch next ? rows only
-- Selects.changedLater
select "orders"."id" from "orders" where "orders"."id" > ? order by "orders"."id"
select "orders"."id" from "orders" where ("orders"."id" > ? and "orders"."status" = ?) order by "orders"."id"
select "orders"."id" from "orders" where ("orders"."id" > ? or "orders"."buyer_id" = ?) order by "orders"."id"
select "orders"."id" from "orders" where (("orders"."id" > ? and "orders"."status" = ?) or "orders"."buyer_id" = ?) order by "orders"."id"
-- Selects.derived
select "customers"."name", "latest"."last" from "customers" join (select "orders"."buyer_id", max("orders"."id") as "last" from "orders" group by "orders"."buyer_id") as "latest" on "latest"."buyer_id" = "customers"."id" where "latest"."last" > ?
select "latest"."buyer_id", "latest"."last" from (select "orders"."buyer_id", max("orders"."id") as "last" from "orders" group by "orders"."buyer_id") as "latest"
-- Selects.derivedWithoutName
select "alias_132323717"."id" from (select "orders"."id" from "orders") as "alias_132323717"
select count(*) from (select "orders"."id" from "orders") as "alias_132323717"
-- Selects.grouped
select "orders"."status" as "s" from "orders" group by "s" order by "s", "s" desc, 1
select "orders"."status" from "orders" group by "orders"."status", "orders"."buyer_id" having (count(*) > ? and max("orders"."total") < ? and count(*) < ?)
-- Selects.joins
select "orders"."id" from "orders" cross join "customers"
select "orders"."id" from "orders" join "customers" on "customers"."id" = "orders"."buyer_id"
select "orders"."id" from "orders" join "customers" on ("customers"."id" = "orders"."buyer_id" or "customers"."id" = ?) join "order_lines" on (true)
select "orders"."id" from "orders" join "customers" using ("id")
select "orders"."id" from "orders" left outer join "customers" on ("customers"."id" = "orders"."buyer_id" and "customers"."active" = true)
select "orders"."id" from "orders" natural join "customers"
select "orders"."id" from "orders" right outer join "customers" on "customers"."id" = "orders"."buyer_id"
-- Selects.lateralOne
select "customers"."id" from "customers" left outer join lateral (select "orders"."id" from "orders" where "orders"."buyer_id" = "customers"."id" order by "orders"."id" desc fetch next ? rows only) as "last" on true
select "customers"."id" from "customers", lateral (select "orders"."id" from "orders" where "orders"."buyer_id" = "customers"."id" order by "orders"."id" desc fetch next ? rows only) as "last"
select "customers"."id", "last"."id" from "customers" cross join lateral (select "orders"."id" from "orders" where "orders"."buyer_id" = "customers"."id" order by "orders"."id" desc fetch next ? rows only) as "last"
-- Selects.leftJoinKept
select "customers".*, count("orders"."id") from "customers" left outer join "orders" on ("orders"."buyer_id" = "customers"."id" and ("orders"."status" = ? or "orders"."status" = ?)) group by "customers"."id", "customers"."name"
-- Selects.lockedByKey
select "orders"."id" from "orders" for no key update
-- Selects.locks
select "orders"."id" from "orders" for share
select "orders"."id" from "orders" for update nowait
select "orders"."id" from "orders" for update of "orders"
select "orders"."id" from "orders" where "orders"."id" = ? order by "orders"."id" fetch next ? rows only for update of "orders" skip locked
-- Selects.nestedJoin
select "orders"."id" from "orders" join "customers" on "customers"."id" = "orders"."buyer_id" where "customers"."name" = ?
select "orders"."id" from "orders" left outer join ("customers" join "order_lines" on "order_lines"."id" = "customers"."id") on "customers"."id" = "orders"."buyer_id"
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at", "customers"."id", "customers"."name", "customers"."email", "customers"."active" from "orders" join "customers" on "customers"."id" = "orders"."buyer_id"
-- Selects.ofNames
select "id" from "app"."other"
select "x"."id" from "other" as "x"
select * from "other"
select * from other
select x.id from other as "x" where x.id = ?
-- Selects.ofUnion
select count(*) as "c" from (select "orders"."id" from "orders" union select "customers"."id" from "customers") as "t" ("v0")
select count(*) from (select "orders"."id" from "orders" union all select "customers"."id" from "customers") as "u"
-- Selects.oneOfEach
select distinct on ("orders"."id") "orders"."status" from "orders"
-- Selects.ordered
select "orders"."id" from "orders" order by "orders"."id" asc
select "orders"."id" from "orders" order by "orders"."id" asc nulls last, "orders"."status" desc nulls first
select "orders"."id" from "orders" order by 1
select "orders"."id" from "orders" order by case "orders"."status" when ? then ? when ? then ? end asc
select "orders"."id" from "orders" order by lower("orders"."status") asc, count(*) desc
-- Selects.orderedBy
select "orders"."id" from "orders" order by "orders"."id" desc
select "orders"."id" from "orders" order by "orders"."status" asc
-- Selects.pages
select "orders"."id" from "orders" fetch next 1 rows only
select "orders"."id" from "orders" order by "orders"."id" offset ? rows
select "orders"."id" from "orders" order by "orders"."id" offset ? rows fetch next ? rows only
select "orders"."id" from "orders" where "orders"."id" > ? order by "orders"."id" fetch next ? rows only
select "orders"."id" from "orders" where ("orders"."id" > ? or ("orders"."id" = ? and "orders"."status" < ?)) order by "orders"."id" asc, "orders"."status" desc fetch next ? rows only
select "orders"."id" from "orders" where ("orders"."id", "orders"."status") < (?, ?) order by "orders"."id" desc, "orders"."status" desc fetch next ? rows only
-- Selects.parts
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders"
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at", "customers"."name" from "orders" join "customers" on "customers"."id" = "orders"."buyer_id"
select "orders"."id", "orders"."status" from "orders"
select "orders".* from "orders"
select * from "orders"
select * from "orders" where "orders"."id" = ?
select 0 as "zero" from "orders"
select 1 as "one"
select 1 as "one" from "orders"
select count(*) from "orders" where "orders"."id" > ?
select distinct "orders"."status", "orders"."id" from "orders"
select row ("orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at") as "orders" from "orders"
-- Selects.renamedColumns
select "t"."a", "t"."b" from (select "orders"."id", "orders"."status" from "orders") as "t" ("a", "b")
-- Selects.scalar
select "customers"."id" from "customers" where "customers"."id" = (select max("orders"."buyer_id") from "orders")
select "customers"."id", (select count(*) from "orders" where "orders"."buyer_id" = "customers"."id") from "customers"
select "customers"."id", (select count(*) from "orders") as "n" from "customers"
select "customers"."id", (select max("orders"."id") from "orders") from "customers"
-- Selects.severalTables
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at", "customers"."id", "customers"."name", "customers"."email", "customers"."active" from "orders" join "customers" on "customers"."id" = "orders"."buyer_id"
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at", "customers"."id", "customers"."name", "customers"."email", "customers"."active" from "orders", "customers" where "customers"."id" = "orders"."buyer_id"
-- Selects.short_
select "orders"."id" from "orders"
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders"
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" fetch next ? rows only
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where "orders"."id" = ? fetch next ? rows only
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where ("orders"."id" = ? and "orders"."status" = ?)
select "orders"."status" from "orders" where "orders"."id" = ?
select ?
select count(*) as "c" from (select "orders"."id", "customers"."id" from "orders" cross join "customers") as "t" ("v0", "v1")
select count(*) as "c" from (select 1 as "one" from "orders") as "t" ("v0")
select count(*) from "orders"
select exists (select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where "orders"."id" = ?)
select exists (select 1 as "one" from "orders" join "customers" on "customers"."id" = "orders"."buyer_id" where "customers"."id" = ?)
select exists (select 1 as "one" from "orders")
-- Selects.subqueries
select "customers"."id" from "customers" where "customers"."id" in (select "orders"."buyer_id" from "orders" fetch next ? rows only)
select "customers"."id" from "customers" where "customers"."id" not in (select distinct "orders"."buyer_id" from "orders")
select "customers"."id" from "customers" where (exists (select 1 as "one" from "orders") and not exists (select 1 as "one" from "orders" where "orders"."id" = ?))
select "customers"."id" from "customers" where not exists (select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders")
-- Selects.twoAliases
select "a"."id", "a"."buyer_id", "a"."status", "a"."total", "a"."placed_at" from "orders" as "a" where "a"."id" = ?
select "a"."id", "b"."id" from "orders" as "a" join "orders" as "b" on "a"."buyer_id" = "b"."buyer_id" where "a"."id" < "b"."id"
select "c"."id" from "orders" as "c"
-- Selects.typed
select total * 2 as "double", coalesce("orders"."status", ?) from "orders"
-- Selects.unions
((select "orders"."id" from "orders") union (select "customers"."id" from "customers")) union all (select "order_lines"."id" from "order_lines")
(select "orders"."id" from "orders" order by "orders"."id" fetch next ? rows only) union (select "customers"."id" from "customers" order by "customers"."id" fetch next ? rows only)
(select "orders"."id" from "orders") union (select "customers"."id" from "customers" union select "order_lines"."id" from "order_lines")
select "orders"."id" from "orders" except select "customers"."id" from "customers"
select "orders"."id" from "orders" intersect select "customers"."id" from "customers"
select "orders"."id" from "orders" union all select "customers"."id" from "customers" order by "id" desc
select "orders"."id" from "orders" union all select "customers"."id" from "customers" order by id fetch next ? rows only
select "orders"."id" from "orders" union all select "customers"."id" from "customers" union all select "order_lines"."id" from "order_lines"
select "orders"."id" from "orders" union select "customers"."id" from "customers"
-- Selects.windows
select "orders"."id", row_number() over (partition by "orders"."buyer_id" order by "orders"."id" desc) as "n" from "orders"
select count(*) over (), sum("orders"."total") over (partition by "orders"."buyer_id" order by "orders"."id" rows unbounded preceding) from "orders"
select rank() over (order by "orders"."id"), dense_rank() over (order by "orders"."id"), lag("orders"."id") over (order by "orders"."id"), lead("orders"."id", 2) over (order by "orders"."id"), first_value("orders"."id") over (partition by "orders"."status" order by "orders"."id") from "orders"
-- Selects.with
with "big" as (select "orders"."id", "orders"."buyer_id" from "orders" where "orders"."total" > ?) select "big"."id" from "big"
with "big" as (select "orders"."id", "orders"."buyer_id" from "orders" where "orders"."total" > ?) select "big"."id", "big"."buyer_id" from "big"
with "few" as (select "orders"."id" from "orders" fetch next ? rows only) select * from "few"
with "few"("a") as (select "orders"."id" from "orders"), "big" as (select "orders"."id", "orders"."buyer_id" from "orders" where "orders"."total" > ?) select "few"."a" from "few"
-- Selects.withRecursive
with recursive "tree" as (select "orders"."id" from "orders" where "orders"."id" = ? union all select "orders"."id" from "orders" join "tree" on "tree"."id" = "orders"."buyer_id") select * from "tree"
-- Fields.absent
select "orders"."id", null from "orders" group by "orders"."id" order by "orders"."id"
select coalesce(null, "orders"."status"), count(*) from "orders" where "orders"."status" = null
-- Fields.arithmetic
select ("orders"."total" + ?), ("orders"."total" + "orders"."id"), ("orders"."total" - ?), ("orders"."total" - ?), ("orders"."total" - ?), ("orders"."total" * ?), ("orders"."total" * ?), ("orders"."total" * ?) from "orders"
select ("orders"."total" / ?), ("orders"."total" / ?), mod("orders"."id", ?), -"orders"."id", (((("orders"."id" + ?) + ?) - ?) + "orders"."id" + ?), (("orders"."id" + ?) * ?), -"orders"."id" from "orders"
-- Fields.bits
select ("orders"."id" & ?), ("orders"."id" | ?), ("orders"."id" & ?), ("orders"."id" << ?) from "orders"
-- Fields.bools
select bool_or(("orders"."id" = ?)), bool_and(("orders"."id" = ?)), bool_and(("orders"."id" = ?)) from "orders"
-- Fields.cases
select case when "orders"."id" = ? then ? else ? end, case when "orders"."id" = ? then ? when "orders"."id" > ? then "orders"."status" end, case when "orders"."id" = ? then 1 else 0 end as "one", case when "orders"."id" = ? then ? else ? end, case "orders"."status" when ? then ? when ? then ? else ? end, case "orders"."status" when ? then ? else ? end, case when "orders"."id" is null then ? end from "orders"
select sum(case when "orders"."id" = ? then ? else ? end) as "ones", count(case when "orders"."id" = ? then ? end), case when "orders"."id" = ? then ? else ? end, case when "orders"."status" is not distinct from ? then ? else ? end from "orders"
-- Fields.castToClasses
select cast("orders"."status" as double precision), cast("orders"."status" as real), cast("orders"."status" as smallint), cast("orders"."status" as boolean), cast("orders"."status" as time), cast("orders"."status" as decimal), cast("orders"."status" as numeric) from "orders"
select cast(null as timestamp with time zone), cast("orders"."status" as timestamp with time zone), cast("orders"."status" as timestamp with time zone), cast("orders"."status" as uuid), cast("orders"."status" as time with time zone) from "orders"
-- Fields.casts
select cast("orders"."id" as varchar), cast("orders"."id" as varchar), cast("orders"."id" as varchar(10)), cast("orders"."id" as int), cast("orders"."status" as bigint), cast("orders"."status" as int), cast("orders"."id" as numeric), cast("orders"."id" as numeric(10, 2)), cast("orders"."status" as date), cast("orders"."status" as timestamp), cast("orders"."id" as boolean), cast("orders"."id" as double precision), cast(null as varchar), cast(null as bigint), "orders"."id", cast(? as int), cast(? as varchar), cast("orders"."id" as text), cast("orders"."id" as date), cast("orders"."id" as real), cast("orders"."id" as smallint) from "orders"
-- Fields.chains
select ("order_lines"."quantity" + ? + ?), ("order_lines"."quantity" + ? + "order_lines"."quantity"), ("order_lines"."quantity" + "order_lines"."quantity" + "order_lines"."quantity"), ("order_lines"."quantity" * ? * ?), ("order_lines"."quantity" + "order_lines"."quantity" + ?), ("order_lines"."quantity" * "order_lines"."quantity" * ?) from "order_lines"
select (("orders"."total" + ?) + ?), ("orders"."total" + "orders"."total" + "orders"."total"), (sum("orders"."total") + sum("orders"."id") + sum("orders"."id")), ((sum("orders"."id") + max("orders"."id")) + ?), (count(*) + count(*) + count(*)), (("orders"."total" * "orders"."total") * "orders"."id"), (? + ? + ?), ("orders"."id" + "orders"."buyer_id" + "orders"."id") from "orders"
-- Fields.conditions
select ("orders"."id" = ?), ("orders"."id" = ? and "orders"."id" = ?) as "both", exists (select 1 as "one" from "customers"), (not ("orders"."id" = ?)), true, ("orders"."id" is null) as "empty" from "orders"
select ("orders"."id" = ?), exists (select 1 as "one" from "customers"), exists (select 1 as "one" from "customers") as "there" from "orders"
-- Fields.counts
select count(*), count("orders"."id"), count(distinct "orders"."status"), count(distinct ("orders"."status", "orders"."id")), count(*) filter (where "orders"."id" > ?), count(*) as "n" from "orders"
-- Fields.functions
select a ? b '?' "?" + ?, '{0}' || "orders"."status" from "orders"
select f("orders"."id", ?), "app"."g"(), now(), f("orders"."id", "orders"."id"), f(?), status || ?, a + "orders"."id", bit("orders"."id"), current_user from "orders"
-- Fields.json
select json_build_object(?, "orders"."id", ?, "orders"."status"), json_build_array("orders"."id", "orders"."status"), json_agg("orders"."id") from "orders"
select jsonb_build_object(?, "orders"."id"), jsonb_agg("orders"."id") from "orders"
-- Fields.lines
select ("order_lines"."quantity" * "orders"."total") as "sum", sum(("order_lines"."quantity" * "orders"."total")), ("order_lines"."quantity" + ?), (cast("order_lines"."quantity" as numeric) / "order_lines"."quantity"), (min("order_lines"."quantity") - max("order_lines"."quantity")) from "orders" join "order_lines" on "order_lines"."order_id" = "orders"."id"
-- Fields.lists
select string_agg("orders"."status", ','), string_agg(distinct "orders"."status", ','), string_agg("orders"."status", '; '), string_agg("orders"."status", '-' order by "orders"."id"), string_agg("orders"."status", ',' order by "orders"."id"), "orders"."id", "orders"."status" from "orders"
-- Fields.missing
select coalesce("orders"."status", ?), coalesce("orders"."status", "orders"."status", ?), coalesce("orders"."status", ?), nullif("orders"."status", ?), coalesce("orders"."status", ?), case when "orders"."status" is not null then ? else ? end, coalesce("orders"."status", ?) from "orders"
-- Fields.named
select ?, ?, ? as "a", "orders"."id" as "id", ("orders"."id" + ?) as "other" from "orders"
-- Fields.names
select "a", "a"."b", "A b", c, plain, "a" as "x", "a" as "Y", "orders"."id" as "status", "orders"."id" as low, "q""q`q" from "orders"
-- Fields.numbers
select round("orders"."total"), round(cast("orders"."total" as numeric), ?), floor("orders"."total"), ceil("orders"."total"), abs("orders"."total"), sqrt("orders"."total"), power("orders"."total", ?), greatest("orders"."id", "orders"."buyer_id"), least("orders"."id", ?), sign("orders"."total"), cast(trunc(cast("orders"."total" as numeric), ?) as decimal(10, 2)), random() from "orders"
-- Fields.selectedList
select "orders"."id", ("orders"."id" in (?)) as "chosen" from "orders"
select "orders"."id", ("orders"."id" in (?, ?)) as "chosen" from "orders"
select "orders"."id", (false) as "chosen" from "orders"
-- Fields.sums
select sum("orders"."total"), avg("orders"."total"), min("orders"."id"), max("orders"."id"), sum(distinct "orders"."total"), sum("orders"."total") filter (where "orders"."status" = ?), max("orders"."id") from "orders"
-- Fields.texts
select (cast("orders"."id" as varchar) || "orders"."status") from "orders"
select lower("orders"."status"), upper("orders"."status"), trim("orders"."status"), ltrim("orders"."status"), rtrim("orders"."status"), char_length("orders"."status"), ("orders"."status" || ?), (("orders"."status" || ' ') || "orders"."status"), (("orders"."status" || ?) || ?), (? || ?) from "orders"
select substring("orders"."status", ?), substring("orders"."status", ?, ?), left("orders"."status", ?), right("orders"."status", ?), replace("orders"."status", ?, ?), position(? in "orders"."status"), repeat("orders"."status", ?), lpad("orders"."status", ?, ?), md5("orders"."status"), reverse("orders"."status"), upper("orders"."status"), char_length("orders"."status") from "orders"
-- Fields.times
select cast("orders"."placed_at" as date) from "orders"
select cast(? as date), cast(? as timestamp), cast(? as uuid), cast(? as double precision) from "orders"
select current_timestamp, current_date, current_time, current_timestamp, current_date, cast(current_timestamp as timestamp with time zone), cast(current_timestamp as timestamp with time zone), current_timestamp from "orders"
select extract(year from "orders"."placed_at"), extract(month from "orders"."placed_at"), extract(day from "orders"."placed_at"), extract(hour from "orders"."placed_at"), extract(minute from "orders"."placed_at"), extract(second from "orders"."placed_at"), extract(year from "orders"."placed_at"), (extract(dow from "orders"."placed_at") + 1), extract(quarter from "orders"."placed_at"), extract(epoch from "orders"."placed_at"), extract(week from "orders"."placed_at") from "orders"
-- Fields.timesInText
select date '2026-01-02', timestamp '2026-01-02 03:04:00.0' from "orders"
-- Fields.timesLater
select ("orders"."placed_at" + ? * interval '1 day'), ("orders"."placed_at" + ? * interval '1 hour'), ("orders"."placed_at" + -? * interval '1 day'), ("orders"."placed_at" + ? * interval '1 day'), ("orders"."placed_at" + -? * interval '1 day'), ("orders"."placed_at" - "orders"."placed_at") from "orders"
-- Fields.values
select ?, ?, ?, ?, ?, 'it''s', 1, cast(1.5E0 as double precision), true, null, ?, ?, 'a' as "x", ? as "five", 0, 1, 'a\b' from "orders"
-- Conditions.combined
select "orders"."id" from "orders"
select "orders"."id" from "orders" where "orders"."id" = ?
select "orders"."id" from "orders" where "orders"."status" = ?
select "orders"."id" from "orders" where ("orders"."id" = ? and "orders"."id" = ? and "orders"."id" = ?)
select "orders"."id" from "orders" where ("orders"."id" = ? and "orders"."id" = ?)
select "orders"."id" from "orders" where ("orders"."id" = ? and ("orders"."id" = ? or "orders"."id" = ?))
select "orders"."id" from "orders" where ("orders"."id" = ? and not ("orders"."id" = ? or "orders"."id" = ?))
select "orders"."id" from "orders" where ("orders"."id" = ? and not ("orders"."id" = ?))
select "orders"."id" from "orders" where ("orders"."id" = ? and true)
select "orders"."id" from "orders" where ("orders"."id" = ? or "orders"."id" = ? or "orders"."id" = ?)
select "orders"."id" from "orders" where ("orders"."id" = ? or "orders"."id" = ?)
select "orders"."id" from "orders" where ("orders"."id" = ? or ("orders"."id" = ? and "orders"."id" = ?))
select "orders"."id" from "orders" where ("orders"."id" = ? or not ("orders"."id" = ?))
select "orders"."id" from "orders" where ("orders"."id" = ?) <> ("orders"."id" = ?)
select "orders"."id" from "orders" where (("orders"."id" = ? and "orders"."id" = ?) or "orders"."id" = ?)
select "orders"."id" from "orders" where (false or "orders"."id" = ?)
select "orders"."id" from "orders" where (true and "orders"."id" = ?)
select "orders"."id" from "orders" where false
select "orders"."id" from "orders" where not ("orders"."id" = ? and "orders"."id" = ?)
select "orders"."id" from "orders" where not ("orders"."id" = ?)
select "orders"."id" from "orders" where not (true)
select "orders"."id" from "orders" where not true
select "orders"."id" from "orders" where true
-- Conditions.compared
select "orders"."id" from "orders" where "orders"."id" < ?
select "orders"."id" from "orders" where "orders"."id" <= ?
select "orders"."id" from "orders" where "orders"."id" <> ?
select "orders"."id" from "orders" where "orders"."id" = "orders"."buyer_id"
select "orders"."id" from "orders" where "orders"."id" = ("orders"."buyer_id" + ?)
select "orders"."id" from "orders" where "orders"."id" = 1
select "orders"."id" from "orders" where "orders"."id" = ?
select "orders"."id" from "orders" where "orders"."id" > ?
select "orders"."id" from "orders" where "orders"."id" >= ?
select "orders"."id" from "orders" where "orders"."status" is distinct from ?
select "orders"."id" from "orders" where "orders"."status" is not distinct from ?
select "orders"."id" from "orders" where lower("orders"."status") <> lower(?)
-- Conditions.eachOf
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders"
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where "orders"."id" = ?
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where ("orders"."id" = ? or "orders"."id" = ?)
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where ("orders"."status" = ? and "orders"."id" = ?)
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where ("orders"."status" = ? and ("orders"."id" = ? or "orders"."id" = ?))
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where ("orders"."status" = ? and false)
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where false
-- Conditions.empty
select "orders"."id" from "orders" where "customers"."active" = false
select "orders"."id" from "orders" where "customers"."active" = true
select "orders"."id" from "orders" where "orders"."status" <> ?
select "orders"."id" from "orders" where "orders"."status" = ?
select "orders"."id" from "orders" where "orders"."status" in ('yes', 'YES', 'TRUE', 'enabled', '1', '1.0', 't', 'T', 'true', 'y', 'Y', 'ENABLED', 'on', 'ON')
select "orders"."id" from "orders" where "orders"."status" is not null
select "orders"."id" from "orders" where "orders"."status" is null
-- Conditions.helper
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where "orders"."buyer_id" = ?
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where ("orders"."status" = ? and "orders"."buyer_id" = ?)
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where ("orders"."status" = ? and true)
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where true
-- Conditions.lists
select "orders"."id" from "orders" where "orders"."id" in ("orders"."buyer_id", ?)
select "orders"."id" from "orders" where "orders"."id" in (?)
select "orders"."id" from "orders" where "orders"."id" in (?, ?)
select "orders"."id" from "orders" where "orders"."id" not in (?)
select "orders"."id" from "orders" where "orders"."id" not in (?, ?)
select "orders"."id" from "orders" where "orders"."status" in (?, ?)
select "orders"."id" from "orders" where "orders"."status" in (?, ?, ?)
select "orders"."id" from "orders" where false
select "orders"."id" from "orders" where true
-- Conditions.plain
select "orders"."id" from "orders" where "customers"."active"
select "orders"."id" from "orders" where "customers"."active" = "customers"."active"
select "orders"."id" from "orders" where ("orders"."id" = ? and (b > ?))
select "orders"."id" from "orders" where ("orders"."id" = ? or (b))
select "orders"."id" from "orders" where ("orders"."id" = ?)
select "orders"."id" from "orders" where ((a = ?) and "orders"."id" = ?)
select "orders"."id" from "orders" where (a = 1)
select "orders"."id" from "orders" where (a = ?)
select "orders"."id" from "orders" where ?
select "orders"."id" from "orders" where done
select "orders"."id" from "orders" where not ("customers"."active")
select "orders"."id" from "orders" where not (a = 1)
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where ((a = 5) and (b))
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where (a = ?)
-- Conditions.ranges
select "orders"."id" from "orders" where "orders"."id" between "orders"."buyer_id" and ?
select "orders"."id" from "orders" where "orders"."id" between ? and ?
select "orders"."id" from "orders" where "orders"."id" between symmetric ? and ?
select "orders"."id" from "orders" where "orders"."id" not between ? and ?
select "orders"."id" from "orders" where (("orders"."id" between ? and ? and "orders"."status" = ?) or "orders"."id" is null)
-- Conditions.reduced
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders"
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where "orders"."buyer_id" = ?
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where "orders"."status" = ?
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where ("orders"."status" = ? and "orders"."buyer_id" = ?)
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where ("orders"."status" = ? or "orders"."buyer_id" = ?)
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where false
-- Conditions.rows
select "orders"."id" from "orders" where ("orders"."id", "orders"."status") <> (?, ?)
select "orders"."id" from "orders" where ("orders"."id", "orders"."status") = (?, ?)
select "orders"."id" from "orders" where ("orders"."id", "orders"."status") > (?, ?)
select "orders"."id" from "orders" where ("orders"."id", "orders"."status") in ((?, ?), (?, ?))
select "orders"."id" from "orders" where ("orders"."id", "orders"."status") in (select "customers"."id", "customers"."name" from "customers")
-- Conditions.several
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders"
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where "orders"."id" = ?
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where ("orders"."id" = ? and "orders"."id" = ? and "orders"."id" = ?)
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where ("orders"."id" = ? and "orders"."id" = ?)
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where (("orders"."id" = ? or "orders"."id" = ?) and "orders"."id" = ?)
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at" from "orders" where (("orders"."id" = ? or exists (select 1 as "one")) and not ("orders"."id" = ?))
-- Conditions.subqueries
select "orders"."id" from "orders" where "orders"."id" <> (select max("customers"."id") from "customers")
select "orders"."id" from "orders" where "orders"."id" = any (select "customers"."id" from "customers")
select "orders"."id" from "orders" where "orders"."id" > all (select "customers"."id" from "customers")
select "orders"."id" from "orders" where (exists (select 1 as "one" from "customers") and "orders"."id" = ?)
select "orders"."id" from "orders" where exists (select "customers"."id" from "customers")
select "orders"."id" from "orders" where not exists (select "customers"."id", "customers"."name", "customers"."email", "customers"."active" from "customers")
-- Conditions.texts
select "orders"."id" from "orders" where "orders"."status" ilike "orders"."status"
select "orders"."id" from "orders" where "orders"."status" ilike ('%' || replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_')) escape '!'
select "orders"."id" from "orders" where "orders"."status" ilike (('%' || replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_')) || '%') escape '!'
select "orders"."id" from "orders" where "orders"."status" ilike (replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_') || '%') escape '!'
select "orders"."id" from "orders" where "orders"."status" ilike ?
select "orders"."id" from "orders" where "orders"."status" like ('%' || replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_')) escape '!'
select "orders"."id" from "orders" where "orders"."status" like (('%' || ?) || '%')
select "orders"."id" from "orders" where "orders"."status" like (('%' || replace(replace(replace("orders"."status", '!', '!!'), '%', '!%'), '_', '!_')) || '%') escape '!'
select "orders"."id" from "orders" where "orders"."status" like (('%' || replace(replace(replace('b', '!', '!!'), '%', '!%'), '_', '!_')) || '%') escape '!'
select "orders"."id" from "orders" where "orders"."status" like (('%' || replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_')) || '%') escape '!'
select "orders"."id" from "orders" where "orders"."status" like (replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_') || '%') escape '!'
select "orders"."id" from "orders" where "orders"."status" like ?
select "orders"."id" from "orders" where "orders"."status" like ? escape '!'
select "orders"."id" from "orders" where "orders"."status" like ? escape '#'
select "orders"."id" from "orders" where "orders"."status" not ilike ?
select "orders"."id" from "orders" where "orders"."status" not like ?
select "orders"."id" from "orders" where ("orders"."status" ~ ?)
select "orders"."id" from "orders" where cast("orders"."id" as varchar) ilike ?
select "orders"."id" from "orders" where cast("orders"."id" as varchar) like ?
select "orders"."id" from "orders" where lower("orders"."status") = ?
select "orders"."id" from "orders" where lower("orders"."status") like ?
select "orders"."id" from "orders" where not ("orders"."status" ilike (('%' || replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_')) || '%') escape '!')
select "orders"."id" from "orders" where not ("orders"."status" like (('%' || replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_')) || '%') escape '!')
select "orders"."id" from "orders" where not (("orders"."status" ~ ?))
-- Conditions.values
select "orders"."id" from "orders" where "orders"."id" in (?)
select "orders"."id" from "orders" where "orders"."id" in (?, ?)
select "orders"."id" from "orders" where false
-- Changes.byNames
delete from log where a < ?
insert into "log" ("a") values (?) on conflict do nothing
insert into "log" ("a", "b") values (?, ?)
insert into log (a, b) values (?, ?)
insert into log (a, b) values (?, ?) on conflict (a) do update set b = ?
update "log" set "a" = ? where "b" is null
update log set a = ? where b = ?
-- Changes.conflicts
insert into "customers" ("id") values (?) on conflict ("id") do update set "name" = ? returning "customers"."id"
insert into "customers" ("id") values (?) on conflict ("id") do update set "name" = ?, "email" = ?
insert into "customers" ("id") values (?) on conflict on constraint "customers_key" do nothing
insert into "customers" ("id", "name") values (?, ?) on conflict ("email") where "active" = true do nothing
insert into "customers" ("id", "name") values (?, ?) on conflict ("id") do nothing
insert into "customers" ("id", "name") values (?, ?) on conflict ("id") do update set "id" = excluded."id", "name" = excluded."name"
insert into "customers" ("id", "name") values (?, ?) on conflict ("id") do update set "name" = ? where "customers"."active" = true
insert into "customers" ("id", "name") values (?, ?) on conflict ("id") do update set "name" = coalesce(excluded."name", "customers"."name")
insert into "customers" ("id", "name") values (?, ?) on conflict ("id") do update set "name" = excluded."name", "email" = excluded."email", "id" = ("customers"."id" + ?)
insert into "customers" ("id", "name") values (?, ?) on conflict ("id", "name") do update set "name" = excluded."name"
insert into "customers" ("id", "name") values (?, ?) on conflict do nothing
-- Changes.deleteJoined
delete from "orders" using "customers" where "customers"."id" = "orders"."buyer_id"
-- Changes.deletes
delete from "orders" as "o" where "o"."id" = ?
delete from "orders" where "orders"."buyer_id" in (select "customers"."id" from "customers")
delete from "orders" where "orders"."id" in (?)
delete from "orders" where "orders"."id" in (?, ?)
delete from "orders" where "orders"."id" in (select "orders"."id" from "orders" order by "orders"."id" fetch next ? rows only)
delete from "orders" where "orders"."id" in (select "orders"."id" from "orders")
delete from "orders" where ("orders"."status" = ? or "orders"."id" is null)
delete from "orders" where false
delete from "orders" where not exists (select 1 as "one" from "orders" as "x")
-- Changes.insertMany
insert into "orders" ("buyer_id", "status") values (?, ?)
insert into "orders" ("buyer_id", "status") values (?, ?), (?, ?)
-- Changes.insertMap
insert into "customers" ("name") values (?)
insert into "orders" ("buyer_id", "status") values (?, ?)
update "orders" set "buyer_id" = ?, "status" = ? where "orders"."id" = ?
-- Changes.insertRows
insert into "orders" ("buyer_id", "status") values (?, ?)
insert into "orders" ("buyer_id", "status") values (?, ?), (?, ?)
-- Changes.insertSelects
insert into "customers" ("id", "name", "email", "active") select "customers"."id", "customers"."name", "customers"."email", "customers"."active" from "customers"
insert into "customers" ("name") select ? where not exists (select 1 as "one" from "customers")
insert into "customers" ("name", "email") select "customers"."name", ? from "customers" where "customers"."id" = ? on conflict do nothing
-- Changes.inserts
insert into "orders" ("buyer_id") values (?), (?)
insert into "orders" ("buyer_id", "placed_at") values (?, cast(? as timestamp(6)))
insert into "orders" ("buyer_id", "status") values (?, ?)
insert into "orders" ("buyer_id", "status") values (?, lower(?))
insert into "orders" ("buyer_id", "total") values (?, (select max("orders"."total") from "orders"))
insert into "orders" ("id", "buyer_id", "status", "total", "placed_at") values (?, ?, ?, ?, cast(? as timestamp(6)))
insert into "orders" default values
-- Changes.merged
merge into "customers" using (select 1 as "one") as dummy_30260683("one") on "customers"."id" = ? when matched then update set "name" = ? when not matched then insert ("id", "name") values (?, ?)
-- Changes.ofRecord
insert into "customers" ("name", "email") values (?, ?)
insert into "customers" ("name", "email") values (?, ?) on conflict ("id") do update set "name" = ?, "email" = ?
update "customers" set "name" = ?, "email" = ? where "customers"."id" = ?
-- Changes.returned
insert into "orders" ("status") values (?) returning "orders"."id"
insert into "orders" ("status") values (?) returning "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at"
insert into "orders" ("status") values (?) returning "orders"."id", "orders"."status" as "s"
insert into "orders" ("status") values (?) returning *
-- Changes.returnedByUpdate
delete from "orders" where "orders"."id" = ? returning "orders"."id"
update "orders" set "status" = ? where "orders"."id" = ? returning "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."placed_at"
update "orders" set "status" = ? where "orders"."id" = ? returning "orders"."id", "orders"."status"
-- Changes.truncated
truncate table "orders"
-- Changes.truncatedWithAll
truncate table "orders" cascade
truncate table "orders" restart identity cascade
-- Changes.updateJoined
update "orders" set "status" = "customers"."name" from "customers" where "customers"."id" = "orders"."buyer_id"
-- Changes.updatePart
update "orders" set "total" = ? where "orders"."id" = ?
update "orders" set "total" = ?, "buyer_id" = ? where "orders"."id" = ?
update "orders" set "total" = ?, "status" = ? where "orders"."id" = ?
update "orders" set "total" = ?, "status" = ?, "buyer_id" = ? where "orders"."id" = ?
-- Changes.updateQuery
delete from "orders" where "orders"."id" = ?
insert into "orders" ("status") values (?), (?)
update "orders" set "total" = ? where "orders"."id" = ?
update "orders" set "total" = ?, "status" = ? where "orders"."id" = ?
-- Changes.updates
update "orders" as "o" set "status" = ? where "o"."id" = ?
update "orders" set "status" = ?
update "orders" set "status" = ? where "orders"."id" = (select max("orders"."id") from "orders")
update "orders" set "status" = ? where "orders"."id" in (select "orders"."id" from "orders" where "orders"."status" = ? fetch next ? rows only for update skip locked)
update "orders" set "status" = ? where ("orders"."id" in (?, ?) and "orders"."status" <> ?)
update "orders" set "status" = case when "orders"."id" = ? then ? else "orders"."status" end where exists (select 1 as "one" from "customers" where "customers"."id" = "orders"."buyer_id")
update "orders" set "total" = (select sum("order_lines"."quantity") from "order_lines" where "order_lines"."order_id" = "orders"."id") where "orders"."id" = ?
update "orders" set ("status", "total") = row (?, ?) where "orders"."id" = ?
-- Changes.withoutField
insert into "orders" ("id", "status") values (?, ?) on conflict ("id") do update set "status" = ?, "buyer_id" = ?
insert into "orders" ("id", "status") values (?, null) on conflict ("id") do update set "buyer_id" = ?
insert into "orders" ("status", "buyer_id") values (?, ?)
insert into "orders" ("status", "buyer_id") values (null, ?)
update "orders" set "buyer_id" = ? where "orders"."id" = ?
update "orders" set "status" = ? where "orders"."id" = ?
update "orders" set "status" = ?, "buyer_id" = ? where "orders"."id" = ?
-- Records.batchOfQueries
delete from "customers"
delete from "orders"
delete from "orders" where "orders"."id" = 1
delete from a
delete from a where id = ?
delete from b
insert into "orders" ("buyer_id", "status") values (?, ?)
-- Records.batches
delete from "orders" where "orders"."id" = ?
insert into "orders" ("status") values (?)
insert into "orders" default values
update "orders" set "id" = ?, "status" = ? where "orders"."id" = ?
-- Records.executed
delete from "customers" where "customers"."id" = ?
delete from "customers" where "customers"."name" = ?
insert into "customers" ("id", "name") values (?, ?)
update "customers" set "id" = ?, "name" = ? where "customers"."id" = ?
update "customers" set "id" = ?, "name" = ? where "customers"."name" = ?
-- Records.inserted
insert into "customers" ("name") values (?) returning "customers"."id"
update "customers" set "email" = ? where "customers"."id" = ?
-- Records.insertedWithId
insert into "customers" ("id", "name") values (?, ?) returning "customers"."id"
-- Records.insertedWithNothing
insert into "customers" default values returning "customers"."id"
-- Records.merged
insert into "customers" ("id", "name") values (?, ?) on conflict ("id") do update set "id" = excluded."id", "name" = excluded."name" returning "customers"."id"
-- Records.nested
delete from "customers"
delete from "orders" where "orders"."id" = ?
select 1 as "one"
-- Records.ofObject
insert into "customers" ("email") values (?) returning "customers"."id"
insert into "customers" ("name", "email") values (?, ?) returning "customers"."id"
-- Records.taken
insert into "orders" ("buyer_id") values (?) returning "orders"."id"
insert into "orders" ("buyer_id", "status") values (?, ?) returning "orders"."id"
insert into "orders" ("status") values (?) returning "orders"."id"
-- Records.updated
delete from "customers" where "customers"."id" = ?
select "customers"."id", "customers"."name", "customers"."email", "customers"."active" from "customers" where "customers"."id" = ?
update "customers" set "id" = ?, "name" = ? where "customers"."id" = ?
-- Texts.bound
delete from orders where id = ?
select * from orders where a in (?, ?)
-- Texts.many
select * from orders where id in ()
select * from orders where id in (?)
select * from orders where id in (?, ?)
-- Texts.parts
select * from orders o join lines l on l.order_id = o.id where o.id in (?, ?)
select * from orders where id = ?
select a from orders where a = ?
select a, b as "c" from x as "y" join z on y.id = z.id
select count(*) from f(?) as "g"
select count(*) from orders where (status = 'a') group by status order by status desc
-- Texts.put
select * from orders where 1 = 1
select * from orders where 1 = 1 and status = ?
-- Texts.sent
delete from "orders"
delete from orders where status = ?
select "orders"."id" from "orders"
select * from orders where id = ?
select * from orders where id = ? and status = ?
select 1
select count(*) from orders
set x = 1
update orders set status = 'it''s ?' where id = ?
-- Kinds.all
select "depot"."boxes"."shelf" from "depot"."boxes"
select "depot"."boxes"."shelf", "depot"."boxes"."place", "depot"."boxes"."full" from "depot"."boxes"
select "depot"."parcels"."id", "depot"."parcels"."shelf", "depot"."parcels"."place", "depot"."parcels"."label", "depot"."parcels"."note", "depot"."parcels"."weight", "depot"."parcels"."height", "depot"."parcels"."price", "depot"."parcels"."sent_on", "depot"."parcels"."sent_from", "depot"."parcels"."sent_at", "depot"."parcels"."created_at", "depot"."parcels"."content", "depot"."parcels"."extra", "depot"."parcels"."status", "depot"."parcels"."fragile", "depot"."parcels"."picture" from "depot"."parcels" where "depot"."parcels"."id" = cast(? as uuid)
select count(*) from "depot"."boxes"
-- Kinds.along
select "depot"."parcels"."id" from "depot"."parcels" left outer join "depot"."boxes" as "alias_20685746" on ("depot"."parcels"."shelf" = "alias_20685746"."shelf" and "depot"."parcels"."place" = "alias_20685746"."place") where "alias_20685746"."place" = ?
select "depot"."parcels"."id", "alias_20685746"."full" from ("depot"."parcels" left outer join "depot"."boxes" as "alias_20685746" on ("depot"."parcels"."shelf" = "alias_20685746"."shelf" and "depot"."parcels"."place" = "alias_20685746"."place")) where "alias_20685746"."place" = ?
-- Kinds.byKey
select "depot"."parcels"."id" from "depot"."parcels" join "depot"."boxes" on ("depot"."parcels"."shelf" = "depot"."boxes"."shelf" and "depot"."parcels"."place" = "depot"."boxes"."place")
-- Kinds.casts
select cast("depot"."parcels"."status" as varchar), cast("depot"."parcels"."id" as varchar), cast("depot"."parcels"."created_at" as date), cast("depot"."parcels"."content" as varchar), lower(cast("depot"."parcels"."status" as varchar)), cast(? as timestamp with time zone), cast(? as jsonb), cast(? as "depot"."parcel_status"), cast(? as jsonb), cast("depot"."parcels"."content" as json), cast("depot"."parcels"."label" as uuid), cast("depot"."parcels"."label" as timestamp with time zone), cast('sent' as "depot"."parcel_status"), ("depot"."parcels"."weight" * cast(? as double precision)), cast(1.5E0 as double precision) from "depot"."parcels"
-- Kinds.compared
select "depot"."parcels"."id" from "depot"."parcels" where ("depot"."parcels"."label" = ? and "depot"."parcels"."weight" > cast(? as double precision) and "depot"."parcels"."height" < cast(? as real) and "depot"."parcels"."price" >= ? and "depot"."parcels"."sent_on" = cast(? as date) and "depot"."parcels"."sent_from" > cast(? as time(6)) and "depot"."parcels"."sent_at" < cast(? as timestamp(6)) and "depot"."parcels"."created_at" between cast(? as timestamp(6) with time zone) and cast(? as timestamp(6) with time zone) and "depot"."parcels"."content" = cast(? as jsonb) and "depot"."parcels"."status" = cast(? as "depot"."parcel_status") and "depot"."parcels"."status" in (cast(? as "depot"."parcel_status"), cast(? as "depot"."parcel_status")) and "depot"."parcels"."fragile" = ? and "depot"."parcels"."note" like ? and "depot"."parcels"."id" in (cast(? as uuid), cast(? as uuid)) and "depot"."parcels"."status" <> cast(? as "depot"."parcel_status") and "depot"."parcels"."status" = cast('sent' as "depot"."parcel_status"))
-- Kinds.deleted
delete from "depot"."parcels" where "depot"."parcels"."created_at" < cast(? as timestamp(6) with time zone)
-- Kinds.enumByName
insert into log (status) values (cast(? as "depot"."parcel_status"))
select 1 as "one" from log where (status = cast(? as "depot"."parcel_status") and not exists (select 1 as "one" from "depot"."boxes"))
-- Kinds.inText
select cast('00000000-0000-0000-0000-000000000001' as uuid), timestamp with time zone '2026-01-02 03:04:00+00:00' from "depot"."parcels"
-- Kinds.inserted
insert into "depot"."parcels" ("id", "label", "note", "weight", "height", "price", "sent_on", "sent_from", "sent_at", "created_at", "content", "extra", "status", "fragile", "picture") values (cast(? as uuid), ?, ?, cast(? as double precision), cast(? as real), ?, cast(? as date), cast(? as time(6)), cast(? as timestamp(6)), cast(? as timestamp(6) with time zone), cast(? as jsonb), cast(? as json), cast(? as "depot"."parcel_status"), ?, ?)
insert into "depot"."parcels" ("label", "created_at") values (?, cast(current_timestamp as timestamp with time zone)) on conflict ("label") do update set "created_at" = cast(current_timestamp as timestamp with time zone), "note" = excluded."note"
-- Kinds.multisets
select "depot"."parcels"."id", (select coalesce(jsonb_agg(jsonb_build_array("v0", "v1")), jsonb_build_array()) from (select "depot"."boxes"."shelf" as "v0", "depot"."boxes"."place" as "v1" from "depot"."boxes" where "depot"."boxes"."shelf" = "depot"."parcels"."shelf") as t) as "boxes" from "depot"."parcels"
select "depot"."parcels"."id", row ("depot"."parcels"."shelf", "depot"."parcels"."place") as "at" from "depot"."parcels"
-- Kinds.renamed
select "p"."id" from "depot"."parcels" as "p" join "depot"."boxes" on "depot"."boxes"."shelf" = "p"."shelf"
select "p"."id", "p"."shelf", "p"."place", "p"."label", "p"."note", "p"."weight", "p"."height", "p"."price", "p"."sent_on", "p"."sent_from", "p"."sent_at", "p"."created_at", "p"."content", "p"."extra", "p"."status", "p"."fragile", "p"."picture" from "depot"."parcels" as "p" where "p"."label" = ?
select "q"."id" from "depot"."parcels" as "q"
-- Kinds.stored
delete from "depot"."boxes" where ("depot"."boxes"."shelf" = ? and "depot"."boxes"."place" = ?)
insert into "depot"."boxes" ("shelf", "place") values (?, ?) returning "depot"."boxes"."shelf", "depot"."boxes"."place"
insert into "depot"."parcels" ("label", "created_at") values (?, cast(? as timestamp(6) with time zone)) returning "depot"."parcels"."id"
update "depot"."boxes" set "full" = ? where ("depot"."boxes"."shelf" = ? and "depot"."boxes"."place" = ?)
-- Kinds.times
select "depot"."parcels"."id" from "depot"."parcels" where ("depot"."parcels"."created_at" < cast(current_timestamp as timestamp with time zone) and "depot"."parcels"."sent_at" > current_timestamp and "depot"."parcels"."sent_on" = current_date and "depot"."parcels"."created_at" > now() - interval '1 day' and "depot"."parcels"."sent_at" > (current_timestamp + -? * interval '1 day'))
-- Kinds.untyped
select * from t where a = ? and b = ? and c = ? and d = cast(? as "depot"."parcel_status")
select a from t where (a = cast(? as uuid) and b > cast(? as timestamp) and c = cast(? as double precision) and d = ? and e = cast(? as "depot"."parcel_status") and f = cast(? as jsonb) and "g" < cast(? as timestamp with time zone) and h = cast(? as uuid))
-- Kinds.updated
update "depot"."parcels" set "sent_at" = cast(? as timestamp(6)), "status" = cast(? as "depot"."parcel_status"), "content" = cast(? as jsonb), "weight" = ("depot"."parcels"."weight" + cast(? as double precision)), "created_at" = cast(? as timestamp(6) with time zone) where "depot"."parcels"."id" = cast(? as uuid)
-- Arrays.arrays
select "depot"."parcels"."id" from "depot"."parcels" where "depot"."parcels"."id" = any (cast(? as uuid[]))
select "depot"."parcels"."id" from "depot"."parcels" where "depot"."parcels"."label" = any (cast(? as varchar[]))
select array_agg("depot"."parcels"."label"), array_agg(distinct "depot"."parcels"."label"), array_agg("depot"."parcels"."label" order by "depot"."parcels"."id"), array["depot"."parcels"."label", ?], array(select "depot"."parcels"."label" from "depot"."parcels"), cardinality(array["depot"."parcels"."label"]) from "depot"."parcels"
select cast("depot"."parcels"."label" as varchar[]) from "depot"."parcels"
-- Arrays.days
select date_trunc('day', "depot"."parcels"."sent_at"), date_trunc('month', "depot"."parcels"."created_at"), date_trunc('hour', "depot"."parcels"."sent_at") from "depot"."parcels"
-- Arrays.json
select ("depot"."parcels"."content"->?), ("depot"."parcels"."content"->>?), ("depot"."parcels"."extra"->>'a') from "depot"."parcels" where "depot"."parcels"."content" @> cast(? as jsonb)
-- Arrays.sequences
select nextval('"numbers"')
select nextval('numbers')
