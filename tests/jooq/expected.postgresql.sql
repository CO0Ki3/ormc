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
