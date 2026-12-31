-- Search.alias
select `o`.`id`, `o`.`status` as `s` from `orders` as `o` where `o`.`id` = ?
-- Search.all
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders`
-- Search.andInAnd
select `orders`.`id` from `orders` where ((`orders`.`id` = ? and `orders`.`id` = ? and `orders`.`id` = ?) or `orders`.`id` = ?)
-- Search.booleanField
select `customers`.`id` from `customers` where (`customers`.`active` = ? and `customers`.`active` = true and `customers`.`active`)
-- Search.byId
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where `orders`.`id` = ?
-- Search.counted
select count(*) from `orders` where `orders`.`status` = ?
-- Search.countedQuery
select count(*) as `c` from (select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where `orders`.`status` = ?) as `t` (`v0`, `v1`, `v2`, `v3`, `v4`)
-- Search.distinct
select distinct `orders`.`status` from `orders`
-- Search.dslFetch
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where `orders`.`id` = ?
-- Search.exists
select exists (select 1 as `one` from `orders` where `orders`.`id` = ?)
-- Search.existsInWhere
select `customers`.`id` from `customers` where exists (select 1 as `one` from `orders` where `orders`.`buyer_id` = `customers`.`id`)
-- Search.existsQuery
select exists (select 1 as `one` from `orders` where `orders`.`id` = ?)
-- Search.fetchOneOfTable
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where `orders`.`id` = ?
-- Search.grouped
select `orders`.`status`, count(*), sum(`orders`.`total`) as `total` from `orders` group by `orders`.`status` having count(*) > ? order by total desc
-- Search.inQuery
select `customers`.`id` from `customers` where `customers`.`id` in (select `orders`.`buyer_id` from `orders`)
-- Search.joined
select `orders`.`id`, `customers`.`name` from `orders` join `customers` on `customers`.`id` = `orders`.`buyer_id` left outer join `order_lines` on (`order_lines`.`order_id` = `orders`.`id` and `order_lines`.`quantity` > ?) where `customers`.`name` like ?
-- Search.limitOnly
select `orders`.`id` from `orders` limit ?
-- Search.listOfConditions
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders`
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where (`orders`.`status` = ? and `orders`.`buyer_id` = ?)
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where `orders`.`buyer_id` = ?
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where `orders`.`status` = ?
-- Search.locked
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where `orders`.`id` = ? for update
-- Search.names
select id, `o`.`status` from orders o where (id = ? and (total > ?))
-- Search.nullValue
select `orders`.`id` from `orders` where `orders`.`status` = ?
-- Search.operators
select `orders`.`id` from `orders` where (`orders`.`id` in (?) and `orders`.`id` not in (?, ?) and `orders`.`id` between ? and ? and `orders`.`id` >= ? and `orders`.`id` <= ? and `orders`.`status` is null and `orders`.`status` like concat('%', replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_'), '%') escape '!' and `orders`.`status` like concat(replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_'), '%') escape '!' and lower(`orders`.`status`) like lower(?) and lower(`orders`.`status`) like lower(concat('%', replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_'), '%')) escape '!' and lower(`orders`.`status`) = lower(?) and not (`orders`.`status` = ?))
select `orders`.`id` from `orders` where (`orders`.`id` in (?, ?) and `orders`.`id` not in (?, ?) and `orders`.`id` between ? and ? and `orders`.`id` >= ? and `orders`.`id` <= ? and `orders`.`status` is null and `orders`.`status` like concat('%', replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_'), '%') escape '!' and `orders`.`status` like concat(replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_'), '%') escape '!' and lower(`orders`.`status`) like lower(?) and lower(`orders`.`status`) like lower(concat('%', replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_'), '%')) escape '!' and lower(`orders`.`status`) = lower(?) and not (`orders`.`status` = ?))
select `orders`.`id` from `orders` where (false and `orders`.`id` not in (?, ?) and `orders`.`id` between ? and ? and `orders`.`id` >= ? and `orders`.`id` <= ? and `orders`.`status` is null and `orders`.`status` like concat('%', replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_'), '%') escape '!' and `orders`.`status` like concat(replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_'), '%') escape '!' and lower(`orders`.`status`) like lower(?) and lower(`orders`.`status`) like lower(concat('%', replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_'), '%')) escape '!' and lower(`orders`.`status`) = lower(?) and not (`orders`.`status` = ?))
-- Search.optional
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders`
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where (`orders`.`status` = ? and `orders`.`buyer_id` = ?)
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where `orders`.`buyer_id` = ?
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where `orders`.`status` = ?
-- Search.orInAnd
select `orders`.`id` from `orders` where ((`orders`.`id` = ? or `orders`.`id` = ?) and `orders`.`status` <> ? and (`orders`.`id` is not null or `orders`.`id` < ?))
-- Search.plain
select * from orders where id = ?
-- Search.selectAll
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders`
-- Search.selectCount
select count(*) from `orders`
-- Search.skipLocked
select `orders`.`id` from `orders` limit ? for update skip locked
-- Search.some
select `orders`.`id`, `orders`.`status` from `orders` where `orders`.`id` > ? order by `orders`.`id` desc, `orders`.`status` limit ? offset ?
-- Search.trueFirst
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where (true and `orders`.`status` = ?)
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where true
-- Writes.batch
delete from `orders` where `orders`.`id` = 1
delete from `orders` where `orders`.`id` = 2
-- Writes.delete
delete from `orders` where `orders`.`id` = ?
-- Writes.deleteAll
delete from `orders`
-- Writes.executeInsert
insert into `orders` (`status`) values (?)
-- Writes.ignore
insert ignore into `customers` (`id`, `name`) values (?, ?)
-- Writes.ignoreOnKey
insert ignore into `customers` (`id`) values (?)
-- Writes.inTransaction
delete from `orders` where `orders`.`id` = ?
-- Writes.insertColumns
insert into `orders` (`buyer_id`, `status`) values (?, ?), (?, ?)
-- Writes.insertReturning
insert into `orders` (`buyer_id`) values (?)
-- Writes.insertReturningAll
insert into `orders` (`buyer_id`) values (?)
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where `orders`.`id` in (?)
-- Writes.insertSelect
insert into `customers` (`name`) select `orders`.`status` from `orders`
-- Writes.insertSet
insert into `orders` (`buyer_id`, `status`) values (?, ?)
-- Writes.insertValues
insert into `orders` (`buyer_id`, `status`) values (?, ?)
-- Writes.store
insert into `orders` (`buyer_id`, `status`) values (?, ?)
-- Writes.text
delete from orders where id = ?
update orders set status = ? where id = `orders`.`id`
-- Writes.update
update `orders` set `orders`.`status` = ?, `orders`.`total` = (`orders`.`total` + ?) where `orders`.`id` = ?
-- Writes.updateNull
update `orders` set `orders`.`placed_at` = ? where `orders`.`id` = ?
-- Writes.upsert
insert into `customers` (`id`, `name`) values (?, ?) on duplicate key update `customers`.`name` = ?
-- Writes.upsertOnKey
insert into `customers` (`id`) values (?) on duplicate key update `customers`.`name` = ?
-- Selects.built
select `orders`.`id`, `orders`.`status` from `orders` join `customers` on `customers`.`id` = `orders`.`buyer_id` where (`customers`.`id` = ? and `customers`.`active` = ?) order by `orders`.`id` desc limit ? offset ?
select `orders`.`id`, `orders`.`status` from `orders` join `customers` on `customers`.`id` = `orders`.`buyer_id` where (`orders`.`status` = ? and `customers`.`id` = ? and `customers`.`active` = ?) order by `orders`.`id` desc limit ? offset ?
select `orders`.`id`, `orders`.`status` from `orders` order by `orders`.`id` desc limit ? offset ?
select `orders`.`id`, `orders`.`status` from `orders` where `orders`.`status` = ? order by `orders`.`id` desc limit ? offset ?
-- Selects.changedLater
select `orders`.`id` from `orders` where ((`orders`.`id` > ? and `orders`.`status` = ?) or `orders`.`buyer_id` = ?) order by `orders`.`id`
select `orders`.`id` from `orders` where (`orders`.`id` > ? and `orders`.`status` = ?) order by `orders`.`id`
select `orders`.`id` from `orders` where (`orders`.`id` > ? or `orders`.`buyer_id` = ?) order by `orders`.`id`
select `orders`.`id` from `orders` where `orders`.`id` > ? order by `orders`.`id`
-- Selects.derived
select `customers`.`name`, `latest`.`last` from `customers` join (select `orders`.`buyer_id`, max(`orders`.`id`) as `last` from `orders` group by `orders`.`buyer_id`) as `latest` on `latest`.`buyer_id` = `customers`.`id` where `latest`.`last` > ?
select `latest`.`buyer_id`, `latest`.`last` from (select `orders`.`buyer_id`, max(`orders`.`id`) as `last` from `orders` group by `orders`.`buyer_id`) as `latest`
-- Selects.derivedWithoutName
select `alias_132323717`.`id` from (select `orders`.`id` from `orders`) as `alias_132323717`
select count(*) from (select `orders`.`id` from `orders`) as `alias_132323717`
-- Selects.grouped
select `orders`.`status` as `s` from `orders` group by `s` order by `s`, `s` desc, 1
select `orders`.`status` from `orders` group by `orders`.`status`, `orders`.`buyer_id` having (count(*) > ? and max(`orders`.`total`) < ? and count(*) < ?)
-- Selects.joins
select `orders`.`id` from `orders` cross join `customers`
select `orders`.`id` from `orders` join `customers` on (`customers`.`id` = `orders`.`buyer_id` or `customers`.`id` = ?) join `order_lines` on (true)
select `orders`.`id` from `orders` join `customers` on `customers`.`id` = `orders`.`buyer_id`
select `orders`.`id` from `orders` join `customers` using (`id`)
select `orders`.`id` from `orders` left outer join `customers` on (`customers`.`id` = `orders`.`buyer_id` and `customers`.`active` = true)
select `orders`.`id` from `orders` natural join `customers`
select `orders`.`id` from `orders` right outer join `customers` on `customers`.`id` = `orders`.`buyer_id`
-- Selects.lateralOne
select `customers`.`id` from `customers` left outer join lateral (select `orders`.`id` from `orders` where `orders`.`buyer_id` = `customers`.`id` order by `orders`.`id` desc limit ?) as `last` on true
select `customers`.`id` from `customers`, lateral (select `orders`.`id` from `orders` where `orders`.`buyer_id` = `customers`.`id` order by `orders`.`id` desc limit ?) as `last`
select `customers`.`id`, `last`.`id` from `customers` cross join lateral (select `orders`.`id` from `orders` where `orders`.`buyer_id` = `customers`.`id` order by `orders`.`id` desc limit ?) as `last`
-- Selects.leftJoinKept
select `customers`.*, count(`orders`.`id`) from `customers` left outer join `orders` on (`orders`.`buyer_id` = `customers`.`id` and (`orders`.`status` = ? or `orders`.`status` = ?)) group by `customers`.`id`, `customers`.`name`
-- Selects.lockedByKey
select `orders`.`id` from `orders` for no key update
-- Selects.locks
select `orders`.`id` from `orders` for share
select `orders`.`id` from `orders` for update nowait
select `orders`.`id` from `orders` for update of `orders`
select `orders`.`id` from `orders` where `orders`.`id` = ? order by `orders`.`id` limit ? for update of `orders` skip locked
-- Selects.nestedJoin
select `orders`.`id` from `orders` join `customers` on `customers`.`id` = `orders`.`buyer_id` where `customers`.`name` = ?
select `orders`.`id` from `orders` left outer join (`customers` join `order_lines` on `order_lines`.`id` = `customers`.`id`) on `customers`.`id` = `orders`.`buyer_id`
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at`, `customers`.`id`, `customers`.`name`, `customers`.`email`, `customers`.`active` from `orders` join `customers` on `customers`.`id` = `orders`.`buyer_id`
-- Selects.ofNames
select * from `other`
select * from other
select `id` from `app`.`other`
select `x`.`id` from `other` as `x`
select x.id from other as `x` where x.id = ?
-- Selects.ofUnion
select count(*) as `c` from (select `orders`.`id` from `orders` union select `customers`.`id` from `customers`) as `t` (`v0`)
select count(*) from (select `orders`.`id` from `orders` union all select `customers`.`id` from `customers`) as `u`
-- Selects.oneOfEach
select t.`status` from (select `orders`.`status`, row_number() over (partition by `orders`.`id`) as `rn` from `orders`) as t where `rn` = 1
-- Selects.ordered
select `orders`.`id` from `orders` order by 1
select `orders`.`id` from `orders` order by `orders`.`id` asc
select `orders`.`id` from `orders` order by case `orders`.`status` when ? then ? when ? then ? end asc
select `orders`.`id` from `orders` order by case when `orders`.`id` is not null then 0 else 1 end, `orders`.`id` asc, case when `orders`.`status` is not null then 1 else 0 end, `orders`.`status` desc
select `orders`.`id` from `orders` order by lower(`orders`.`status`) asc, count(*) desc
-- Selects.orderedBy
select `orders`.`id` from `orders` order by `orders`.`id` desc
select `orders`.`id` from `orders` order by `orders`.`status` asc
-- Selects.pages
select `orders`.`id` from `orders` limit 1
select `orders`.`id` from `orders` order by `orders`.`id` limit 2147483647 offset ?
select `orders`.`id` from `orders` order by `orders`.`id` limit ? offset ?
select `orders`.`id` from `orders` where (`orders`.`id` > ? or (`orders`.`id` = ? and `orders`.`status` < ?)) order by `orders`.`id` asc, `orders`.`status` desc limit ?
select `orders`.`id` from `orders` where (`orders`.`id`, `orders`.`status`) < (?, ?) order by `orders`.`id` desc, `orders`.`status` desc limit ?
select `orders`.`id` from `orders` where `orders`.`id` > ? order by `orders`.`id` limit ?
-- Selects.parts
select * from `orders`
select * from `orders` where `orders`.`id` = ?
select 0 as `zero` from `orders`
select 1 as `one`
select 1 as `one` from `orders`
select `orders`.* from `orders`
select `orders`.`id` as `orders.id`, `orders`.`buyer_id` as `orders.buyer_id`, `orders`.`status` as `orders.status`, `orders`.`total` as `orders.total`, `orders`.`placed_at` as `orders.placed_at` from `orders`
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders`
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at`, `customers`.`name` from `orders` join `customers` on `customers`.`id` = `orders`.`buyer_id`
select `orders`.`id`, `orders`.`status` from `orders`
select count(*) from `orders` where `orders`.`id` > ?
select distinct `orders`.`status`, `orders`.`id` from `orders`
-- Selects.renamedColumns
select `t`.`a`, `t`.`b` from (select `orders`.`id`, `orders`.`status` from `orders`) as `t` (`a`, `b`)
-- Selects.scalar
select `customers`.`id` from `customers` where `customers`.`id` = (select max(`orders`.`buyer_id`) from `orders`)
select `customers`.`id`, (select count(*) from `orders` where `orders`.`buyer_id` = `customers`.`id`) from `customers`
select `customers`.`id`, (select count(*) from `orders`) as `n` from `customers`
select `customers`.`id`, (select max(`orders`.`id`) from `orders`) from `customers`
-- Selects.severalTables
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at`, `customers`.`id`, `customers`.`name`, `customers`.`email`, `customers`.`active` from `orders` join `customers` on `customers`.`id` = `orders`.`buyer_id`
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at`, `customers`.`id`, `customers`.`name`, `customers`.`email`, `customers`.`active` from `orders`, `customers` where `customers`.`id` = `orders`.`buyer_id`
-- Selects.short_
select ?
select `orders`.`id` from `orders`
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders`
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` limit ?
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where (`orders`.`id` = ? and `orders`.`status` = ?)
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where `orders`.`id` = ? limit ?
select `orders`.`status` from `orders` where `orders`.`id` = ?
select count(*) as `c` from (select 1 as `one` from `orders`) as `t` (`v0`)
select count(*) as `c` from (select `orders`.`id`, `customers`.`id` from `orders` cross join `customers`) as `t` (`v0`, `v1`)
select count(*) from `orders`
select exists (select 1 as `one` from `orders` join `customers` on `customers`.`id` = `orders`.`buyer_id` where `customers`.`id` = ?)
select exists (select 1 as `one` from `orders`)
select exists (select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where `orders`.`id` = ?)
-- Selects.subqueries
select `customers`.`id` from `customers` where (exists (select 1 as `one` from `orders`) and not exists (select 1 as `one` from `orders` where `orders`.`id` = ?))
select `customers`.`id` from `customers` where `customers`.`id` in (select * from (select `orders`.`buyer_id` from `orders` limit ?) as `t`)
select `customers`.`id` from `customers` where `customers`.`id` not in (select distinct `orders`.`buyer_id` from `orders`)
select `customers`.`id` from `customers` where not exists (select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders`)
-- Selects.twoAliases
select `a`.`id`, `a`.`buyer_id`, `a`.`status`, `a`.`total`, `a`.`placed_at` from `orders` as `a` where `a`.`id` = ?
select `a`.`id`, `b`.`id` from `orders` as `a` join `orders` as `b` on `a`.`buyer_id` = `b`.`buyer_id` where `a`.`id` < `b`.`id`
select `c`.`id` from `orders` as `c`
-- Selects.typed
select total * 2 as `double`, coalesce(`orders`.`status`, ?) from `orders`
-- Selects.unions
((select `orders`.`id` from `orders`) union (select `customers`.`id` from `customers`)) union all (select `order_lines`.`id` from `order_lines`)
(select `orders`.`id` from `orders` order by `orders`.`id` limit ?) union (select `customers`.`id` from `customers` order by `customers`.`id` limit ?)
(select `orders`.`id` from `orders`) union (select `customers`.`id` from `customers` union select `order_lines`.`id` from `order_lines`)
select `orders`.`id` from `orders` except select `customers`.`id` from `customers`
select `orders`.`id` from `orders` intersect select `customers`.`id` from `customers`
select `orders`.`id` from `orders` union all select `customers`.`id` from `customers` order by `id` desc
select `orders`.`id` from `orders` union all select `customers`.`id` from `customers` order by id limit ?
select `orders`.`id` from `orders` union all select `customers`.`id` from `customers` union all select `order_lines`.`id` from `order_lines`
select `orders`.`id` from `orders` union select `customers`.`id` from `customers`
-- Selects.windows
select `orders`.`id`, row_number() over (partition by `orders`.`buyer_id` order by `orders`.`id` desc) as `n` from `orders`
select count(*) over (), sum(`orders`.`total`) over (partition by `orders`.`buyer_id` order by `orders`.`id` rows unbounded preceding) from `orders`
select rank() over (order by `orders`.`id`), dense_rank() over (order by `orders`.`id`), lag(`orders`.`id`) over (order by `orders`.`id`), lead(`orders`.`id`, 2) over (order by `orders`.`id`), first_value(`orders`.`id`) over (partition by `orders`.`status` order by `orders`.`id`) from `orders`
-- Selects.with
with `big` as (select `orders`.`id`, `orders`.`buyer_id` from `orders` where `orders`.`total` > ?) select `big`.`id` from `big`
with `big` as (select `orders`.`id`, `orders`.`buyer_id` from `orders` where `orders`.`total` > ?) select `big`.`id`, `big`.`buyer_id` from `big`
with `few` as (select `orders`.`id` from `orders` limit ?) select * from `few`
with `few`(`a`) as (select `orders`.`id` from `orders`), `big` as (select `orders`.`id`, `orders`.`buyer_id` from `orders` where `orders`.`total` > ?) select `few`.`a` from `few`
-- Selects.withRecursive
with recursive `tree` as (select `orders`.`id` from `orders` where `orders`.`id` = ? union all select `orders`.`id` from `orders` join `tree` on `tree`.`id` = `orders`.`buyer_id`) select * from `tree`
-- Fields.absent
select `orders`.`id`, null from `orders` group by `orders`.`id` order by `orders`.`id`
select coalesce(null, `orders`.`status`), count(*) from `orders` where `orders`.`status` = null
-- Fields.arithmetic
select (`orders`.`total` + ?), (`orders`.`total` + `orders`.`id`), (`orders`.`total` - ?), (`orders`.`total` - ?), (`orders`.`total` - ?), (`orders`.`total` * ?), (`orders`.`total` * ?), (`orders`.`total` * ?) from `orders`
select (`orders`.`total` / ?), (`orders`.`total` / ?), mod(`orders`.`id`, ?), -`orders`.`id`, ((((`orders`.`id` + ?) + ?) - ?) + `orders`.`id` + ?), ((`orders`.`id` + ?) * ?), -`orders`.`id` from `orders`
-- Fields.bits
select (`orders`.`id` & ?), (`orders`.`id` | ?), (`orders`.`id` & ?), (`orders`.`id` << ?) from `orders`
-- Fields.bools
select (max(case when `orders`.`id` = ? then 1 else 0 end) = 1), (min(case when `orders`.`id` = ? then 1 else 0 end) = 1), (min(case when `orders`.`id` = ? then 1 else 0 end) = 1) from `orders`
-- Fields.cases
select case when `orders`.`id` = ? then ? else ? end, case when `orders`.`id` = ? then ? when `orders`.`id` > ? then `orders`.`status` end, case when `orders`.`id` = ? then 1 else 0 end as `one`, case when `orders`.`id` = ? then ? else ? end, case `orders`.`status` when ? then ? when ? then ? else ? end, case `orders`.`status` when ? then ? else ? end, case when `orders`.`id` is null then ? end from `orders`
select sum(case when `orders`.`id` = ? then ? else ? end) as `ones`, count(case when `orders`.`id` = ? then ? end), if(`orders`.`id` = ?, ?, ?), case when (`orders`.`status` <=> ?) then ? else ? end from `orders`
-- Fields.castToClasses
select cast(`orders`.`status` as decimal), cast(`orders`.`status` as decimal), cast(`orders`.`status` as signed), cast(`orders`.`status` as unsigned), cast(`orders`.`status` as time), cast(`orders`.`status` as decimal), cast(`orders`.`status` as decimal) from `orders`
select cast(null as instant), cast(`orders`.`status` as instant), cast(`orders`.`status` as timestamp with time zone), cast(`orders`.`status` as char), cast(`orders`.`status` as time with time zone) from `orders`
-- Fields.casts
select cast(`orders`.`id` as char), cast(`orders`.`id` as char), cast(`orders`.`id` as char(10)), cast(`orders`.`id` as signed), cast(`orders`.`status` as signed), cast(`orders`.`status` as signed), cast(`orders`.`id` as decimal), cast(`orders`.`id` as decimal(10, 2)), cast(`orders`.`status` as date), cast(`orders`.`status` as datetime), cast(`orders`.`id` as unsigned), cast(`orders`.`id` as decimal), cast(null as char), cast(null as signed), `orders`.`id`, cast(? as signed), cast(? as char), cast(`orders`.`id` as char), cast(`orders`.`id` as date), cast(`orders`.`id` as decimal), cast(`orders`.`id` as signed) from `orders`
-- Fields.chains
select ((`orders`.`total` + ?) + ?), (`orders`.`total` + `orders`.`total` + `orders`.`total`), (sum(`orders`.`total`) + sum(`orders`.`id`) + sum(`orders`.`id`)), ((sum(`orders`.`id`) + max(`orders`.`id`)) + ?), (count(*) + count(*) + count(*)), ((`orders`.`total` * `orders`.`total`) * `orders`.`id`), (? + ? + ?), (`orders`.`id` + `orders`.`buyer_id` + `orders`.`id`) from `orders`
select (`order_lines`.`quantity` + ? + ?), (`order_lines`.`quantity` + ? + `order_lines`.`quantity`), (`order_lines`.`quantity` + `order_lines`.`quantity` + `order_lines`.`quantity`), (`order_lines`.`quantity` * ? * ?), (`order_lines`.`quantity` + `order_lines`.`quantity` + ?), (`order_lines`.`quantity` * `order_lines`.`quantity` * ?) from `order_lines`
-- Fields.conditions
select (`orders`.`id` = ?), (`orders`.`id` = ? and `orders`.`id` = ?) as `both`, exists (select 1 as `one` from `customers`), (not (`orders`.`id` = ?)), true, (`orders`.`id` is null) as `empty` from `orders`
select (`orders`.`id` = ?), exists (select 1 as `one` from `customers`), exists (select 1 as `one` from `customers`) as `there` from `orders`
-- Fields.counts
select count(*), count(`orders`.`id`), count(distinct `orders`.`status`), count(distinct `orders`.`status`, `orders`.`id`), count(case when `orders`.`id` > ? then 1 end), count(*) as `n` from `orders`
-- Fields.functions
select a ? b '?' "?" + ?, '{0}' || `orders`.`status` from `orders`
select f(`orders`.`id`, ?), `app`.`g`(), now(), f(`orders`.`id`, `orders`.`id`), f(?), status || ?, a + `orders`.`id`, bit(`orders`.`id`), current_user from `orders`
-- Fields.json
set @t = @@group_concat_max_len; set @@group_concat_max_len = 4294967295; select json_object(?, `orders`.`id`), json_merge_preserve('[]', concat('[', group_concat(`orders`.`id` separator ','), ']')) from `orders`; set @@group_concat_max_len = @t;
set @t = @@group_concat_max_len; set @@group_concat_max_len = 4294967295; select json_object(?, `orders`.`id`, ?, `orders`.`status`), json_array(`orders`.`id`, `orders`.`status`), json_merge_preserve('[]', concat('[', group_concat(`orders`.`id` separator ','), ']')) from `orders`; set @@group_concat_max_len = @t;
-- Fields.lines
select (`order_lines`.`quantity` * `orders`.`total`) as `sum`, sum((`order_lines`.`quantity` * `orders`.`total`)), (`order_lines`.`quantity` + ?), (cast(`order_lines`.`quantity` as decimal) / `order_lines`.`quantity`), (min(`order_lines`.`quantity`) - max(`order_lines`.`quantity`)) from `orders` join `order_lines` on `order_lines`.`order_id` = `orders`.`id`
-- Fields.lists
set @t = @@group_concat_max_len; set @@group_concat_max_len = 4294967295; select group_concat(`orders`.`status` separator ','), group_concat(distinct `orders`.`status` separator ','), group_concat(`orders`.`status` separator '; '), group_concat(`orders`.`status` order by `orders`.`id` separator '-'), group_concat(`orders`.`status` order by `orders`.`id` separator ','), `orders`.`id`, `orders`.`status` from `orders`; set @@group_concat_max_len = @t;
-- Fields.missing
select coalesce(`orders`.`status`, ?), coalesce(`orders`.`status`, `orders`.`status`, ?), ifnull(`orders`.`status`, ?), nullif(`orders`.`status`, ?), ifnull(`orders`.`status`, ?), case when `orders`.`status` is not null then ? else ? end, coalesce(`orders`.`status`, ?) from `orders`
-- Fields.named
select ?, ?, ? as `a`, `orders`.`id` as `id`, (`orders`.`id` + ?) as `other` from `orders`
-- Fields.names
select `a`, `a`.`b`, `A b`, c, plain, `a` as `x`, `a` as `Y`, `orders`.`id` as `status`, `orders`.`id` as low, `q"q``q` from `orders`
-- Fields.numbers
select round(`orders`.`total`), round(`orders`.`total`, ?), floor(`orders`.`total`), ceil(`orders`.`total`), abs(`orders`.`total`), sqrt(`orders`.`total`), power(`orders`.`total`, ?), greatest(`orders`.`id`, `orders`.`buyer_id`), least(`orders`.`id`, ?), sign(`orders`.`total`), truncate(`orders`.`total`, ?), rand() from `orders`
-- Fields.selectedList
select `orders`.`id`, (`orders`.`id` in (?)) as `chosen` from `orders`
select `orders`.`id`, (`orders`.`id` in (?, ?)) as `chosen` from `orders`
select `orders`.`id`, (false) as `chosen` from `orders`
-- Fields.sums
select sum(`orders`.`total`), avg(`orders`.`total`), min(`orders`.`id`), max(`orders`.`id`), sum(distinct `orders`.`total`), sum(case when `orders`.`status` = ? then `orders`.`total` end), max(`orders`.`id`) from `orders`
-- Fields.texts
select concat(cast(`orders`.`id` as char), `orders`.`status`) from `orders`
select lower(`orders`.`status`), upper(`orders`.`status`), trim(`orders`.`status`), ltrim(`orders`.`status`), rtrim(`orders`.`status`), char_length(`orders`.`status`), concat(`orders`.`status`, ?), concat(`orders`.`status`, ' ', `orders`.`status`), concat(`orders`.`status`, ?, ?), concat(?, ?) from `orders`
select substring(`orders`.`status`, ?), substring(`orders`.`status`, ?, ?), left(`orders`.`status`, ?), right(`orders`.`status`, ?), replace(`orders`.`status`, ?, ?), position(? in `orders`.`status`), repeat(`orders`.`status`, ?), lpad(`orders`.`status`, ?, ?), md5(`orders`.`status`), reverse(`orders`.`status`), upper(`orders`.`status`), char_length(`orders`.`status`) from `orders`
-- Fields.times
select ?, ?, ?, ? from `orders`
select current_timestamp(), current_date(), current_time(), current_timestamp(), current_date(), cast(current_timestamp() as timestamp with time zone), cast(current_timestamp() as instant), current_timestamp() from `orders`
select date(cast(`orders`.`placed_at` as date)) from `orders`
select extract(year from `orders`.`placed_at`), extract(month from `orders`.`placed_at`), extract(day from `orders`.`placed_at`), extract(hour from `orders`.`placed_at`), extract(minute from `orders`.`placed_at`), extract(second from `orders`.`placed_at`), extract(year from `orders`.`placed_at`), dayofweek(`orders`.`placed_at`), quarter(`orders`.`placed_at`), unix_timestamp(`orders`.`placed_at`), extract(week from `orders`.`placed_at`) from `orders`
-- Fields.timesInText
select {d '2026-01-02'}, {ts '2026-01-02 03:04:00.0'} from `orders`
-- Fields.timesLater
select date_add(`orders`.`placed_at`, interval ? day), date_add(`orders`.`placed_at`, interval ? hour), date_add(`orders`.`placed_at`, interval -? day), date_add(`orders`.`placed_at`, interval ? day), date_add(`orders`.`placed_at`, interval -? day), timestampdiff(microsecond, `orders`.`placed_at`, `orders`.`placed_at`) / 1000 from `orders`
-- Fields.values
select ?, ?, ?, ?, ?, 'it''s', 1, 1.5E0, true, null, ?, ?, 'a' as `x`, ? as `five`, 0, 1, 'a\\b' from `orders`
-- Conditions.combined
select `orders`.`id` from `orders`
select `orders`.`id` from `orders` where ((`orders`.`id` = ? and `orders`.`id` = ?) or `orders`.`id` = ?)
select `orders`.`id` from `orders` where (`orders`.`id` = ? and (`orders`.`id` = ? or `orders`.`id` = ?))
select `orders`.`id` from `orders` where (`orders`.`id` = ? and `orders`.`id` = ? and `orders`.`id` = ?)
select `orders`.`id` from `orders` where (`orders`.`id` = ? and `orders`.`id` = ?)
select `orders`.`id` from `orders` where (`orders`.`id` = ? and not (`orders`.`id` = ? or `orders`.`id` = ?))
select `orders`.`id` from `orders` where (`orders`.`id` = ? and not (`orders`.`id` = ?))
select `orders`.`id` from `orders` where (`orders`.`id` = ? and true)
select `orders`.`id` from `orders` where (`orders`.`id` = ? or (`orders`.`id` = ? and `orders`.`id` = ?))
select `orders`.`id` from `orders` where (`orders`.`id` = ? or `orders`.`id` = ? or `orders`.`id` = ?)
select `orders`.`id` from `orders` where (`orders`.`id` = ? or `orders`.`id` = ?)
select `orders`.`id` from `orders` where (`orders`.`id` = ? or not (`orders`.`id` = ?))
select `orders`.`id` from `orders` where (`orders`.`id` = ? xor `orders`.`id` = ?)
select `orders`.`id` from `orders` where (false or `orders`.`id` = ?)
select `orders`.`id` from `orders` where (true and `orders`.`id` = ?)
select `orders`.`id` from `orders` where `orders`.`id` = ?
select `orders`.`id` from `orders` where `orders`.`status` = ?
select `orders`.`id` from `orders` where false
select `orders`.`id` from `orders` where not (`orders`.`id` = ? and `orders`.`id` = ?)
select `orders`.`id` from `orders` where not (`orders`.`id` = ?)
select `orders`.`id` from `orders` where not (true)
select `orders`.`id` from `orders` where not true
select `orders`.`id` from `orders` where true
-- Conditions.compared
select `orders`.`id` from `orders` where (`orders`.`status` <=> ?)
select `orders`.`id` from `orders` where (not(`orders`.`status` <=> ?))
select `orders`.`id` from `orders` where `orders`.`id` < ?
select `orders`.`id` from `orders` where `orders`.`id` <= ?
select `orders`.`id` from `orders` where `orders`.`id` <> ?
select `orders`.`id` from `orders` where `orders`.`id` = (`orders`.`buyer_id` + ?)
select `orders`.`id` from `orders` where `orders`.`id` = 1
select `orders`.`id` from `orders` where `orders`.`id` = ?
select `orders`.`id` from `orders` where `orders`.`id` = `orders`.`buyer_id`
select `orders`.`id` from `orders` where `orders`.`id` > ?
select `orders`.`id` from `orders` where `orders`.`id` >= ?
select `orders`.`id` from `orders` where lower(`orders`.`status`) <> lower(?)
-- Conditions.eachOf
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders`
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where (`orders`.`id` = ? or `orders`.`id` = ?)
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where (`orders`.`status` = ? and (`orders`.`id` = ? or `orders`.`id` = ?))
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where (`orders`.`status` = ? and `orders`.`id` = ?)
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where (`orders`.`status` = ? and false)
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where `orders`.`id` = ?
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where false
-- Conditions.empty
select `orders`.`id` from `orders` where `customers`.`active` = false
select `orders`.`id` from `orders` where `customers`.`active` = true
select `orders`.`id` from `orders` where `orders`.`status` <> ?
select `orders`.`id` from `orders` where `orders`.`status` = ?
select `orders`.`id` from `orders` where `orders`.`status` in ('yes', 'YES', 'TRUE', 'enabled', '1', '1.0', 't', 'T', 'true', 'y', 'Y', 'ENABLED', 'on', 'ON')
select `orders`.`id` from `orders` where `orders`.`status` is not null
select `orders`.`id` from `orders` where `orders`.`status` is null
-- Conditions.helper
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where (`orders`.`status` = ? and `orders`.`buyer_id` = ?)
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where (`orders`.`status` = ? and true)
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where `orders`.`buyer_id` = ?
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where true
-- Conditions.lists
select `orders`.`id` from `orders` where `orders`.`id` in (?)
select `orders`.`id` from `orders` where `orders`.`id` in (?, ?)
select `orders`.`id` from `orders` where `orders`.`id` in (`orders`.`buyer_id`, ?)
select `orders`.`id` from `orders` where `orders`.`id` not in (?)
select `orders`.`id` from `orders` where `orders`.`id` not in (?, ?)
select `orders`.`id` from `orders` where `orders`.`status` in (?, ?)
select `orders`.`id` from `orders` where `orders`.`status` in (?, ?, ?)
select `orders`.`id` from `orders` where false
select `orders`.`id` from `orders` where true
-- Conditions.plain
select `orders`.`id` from `orders` where ((a = ?) and `orders`.`id` = ?)
select `orders`.`id` from `orders` where (`orders`.`id` = ? and (b > ?))
select `orders`.`id` from `orders` where (`orders`.`id` = ? or (b))
select `orders`.`id` from `orders` where (`orders`.`id` = ?)
select `orders`.`id` from `orders` where (a = 1)
select `orders`.`id` from `orders` where (a = ?)
select `orders`.`id` from `orders` where ?
select `orders`.`id` from `orders` where `customers`.`active`
select `orders`.`id` from `orders` where `customers`.`active` = `customers`.`active`
select `orders`.`id` from `orders` where done
select `orders`.`id` from `orders` where not (`customers`.`active`)
select `orders`.`id` from `orders` where not (a = 1)
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where ((a = 5) and (b))
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where (a = ?)
-- Conditions.ranges
select `orders`.`id` from `orders` where ((`orders`.`id` between ? and ? and `orders`.`status` = ?) or `orders`.`id` is null)
select `orders`.`id` from `orders` where (`orders`.`id` between ? and ? or `orders`.`id` between ? and ?)
select `orders`.`id` from `orders` where `orders`.`id` between ? and ?
select `orders`.`id` from `orders` where `orders`.`id` between `orders`.`buyer_id` and ?
select `orders`.`id` from `orders` where `orders`.`id` not between ? and ?
-- Conditions.reduced
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders`
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where (`orders`.`status` = ? and `orders`.`buyer_id` = ?)
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where (`orders`.`status` = ? or `orders`.`buyer_id` = ?)
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where `orders`.`buyer_id` = ?
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where `orders`.`status` = ?
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where false
-- Conditions.rows
select `orders`.`id` from `orders` where (`orders`.`id`, `orders`.`status`) <> (?, ?)
select `orders`.`id` from `orders` where (`orders`.`id`, `orders`.`status`) = (?, ?)
select `orders`.`id` from `orders` where (`orders`.`id`, `orders`.`status`) > (?, ?)
select `orders`.`id` from `orders` where (`orders`.`id`, `orders`.`status`) in ((?, ?), (?, ?))
select `orders`.`id` from `orders` where (`orders`.`id`, `orders`.`status`) in (select `customers`.`id`, `customers`.`name` from `customers`)
-- Conditions.several
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders`
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where ((`orders`.`id` = ? or `orders`.`id` = ?) and `orders`.`id` = ?)
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where ((`orders`.`id` = ? or exists (select 1 as `one`)) and not (`orders`.`id` = ?))
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where (`orders`.`id` = ? and `orders`.`id` = ? and `orders`.`id` = ?)
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where (`orders`.`id` = ? and `orders`.`id` = ?)
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where `orders`.`id` = ?
-- Conditions.subqueries
select `orders`.`id` from `orders` where (exists (select 1 as `one` from `customers`) and `orders`.`id` = ?)
select `orders`.`id` from `orders` where `orders`.`id` <> (select max(`customers`.`id`) from `customers`)
select `orders`.`id` from `orders` where `orders`.`id` = any (select `customers`.`id` from `customers`)
select `orders`.`id` from `orders` where `orders`.`id` > all (select `customers`.`id` from `customers`)
select `orders`.`id` from `orders` where exists (select `customers`.`id` from `customers`)
select `orders`.`id` from `orders` where not exists (select `customers`.`id`, `customers`.`name`, `customers`.`email`, `customers`.`active` from `customers`)
-- Conditions.texts
select `orders`.`id` from `orders` where `orders`.`id` like ?
select `orders`.`id` from `orders` where `orders`.`status` like ?
select `orders`.`id` from `orders` where `orders`.`status` like ? escape '!'
select `orders`.`id` from `orders` where `orders`.`status` like ? escape '#'
select `orders`.`id` from `orders` where `orders`.`status` like concat('%', ?, '%')
select `orders`.`id` from `orders` where `orders`.`status` like concat('%', replace(replace(replace('b', '!', '!!'), '%', '!%'), '_', '!_'), '%') escape '!'
select `orders`.`id` from `orders` where `orders`.`status` like concat('%', replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_')) escape '!'
select `orders`.`id` from `orders` where `orders`.`status` like concat('%', replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_'), '%') escape '!'
select `orders`.`id` from `orders` where `orders`.`status` like concat('%', replace(replace(replace(`orders`.`status`, '!', '!!'), '%', '!%'), '_', '!_'), '%') escape '!'
select `orders`.`id` from `orders` where `orders`.`status` like concat(replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_'), '%') escape '!'
select `orders`.`id` from `orders` where `orders`.`status` not like ?
select `orders`.`id` from `orders` where `orders`.`status` regexp ?
select `orders`.`id` from `orders` where lower(`orders`.`status`) = ?
select `orders`.`id` from `orders` where lower(`orders`.`status`) like ?
select `orders`.`id` from `orders` where lower(`orders`.`status`) like lower(?)
select `orders`.`id` from `orders` where lower(`orders`.`status`) like lower(`orders`.`status`)
select `orders`.`id` from `orders` where lower(`orders`.`status`) like lower(concat('%', replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_'))) escape '!'
select `orders`.`id` from `orders` where lower(`orders`.`status`) like lower(concat('%', replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_'), '%')) escape '!'
select `orders`.`id` from `orders` where lower(`orders`.`status`) like lower(concat(replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_'), '%')) escape '!'
select `orders`.`id` from `orders` where lower(`orders`.`status`) not like lower(?)
select `orders`.`id` from `orders` where lower(cast(`orders`.`id` as char)) like lower(?)
select `orders`.`id` from `orders` where not (`orders`.`status` like concat('%', replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_'), '%') escape '!')
select `orders`.`id` from `orders` where not (`orders`.`status` regexp ?)
select `orders`.`id` from `orders` where not (lower(`orders`.`status`) like lower(concat('%', replace(replace(replace(?, '!', '!!'), '%', '!%'), '_', '!_'), '%')) escape '!')
-- Conditions.values
select `orders`.`id` from `orders` where `orders`.`id` in (?)
select `orders`.`id` from `orders` where `orders`.`id` in (?, ?)
select `orders`.`id` from `orders` where false
-- Changes.byNames
delete from log where a < ?
insert ignore into `log` (`a`) values (?)
insert into `log` (`a`, `b`) values (?, ?)
insert into log (a, b) values (?, ?)
insert into log (a, b) values (?, ?) on duplicate key update b = ?
update `log` set `a` = ? where `b` is null
update log set a = ? where b = ?
-- Changes.conflicts
insert ignore into `customers` (`id`) values (?)
insert ignore into `customers` (`id`, `name`) values (?, ?)
insert into `customers` (`id`) values (?) on duplicate key update `customers`.`name` = ?
insert into `customers` (`id`) values (?) on duplicate key update `customers`.`name` = ?, `customers`.`email` = ?
insert into `customers` (`id`, `name`) values (?, ?) as `t` on duplicate key update `customers`.`id` = `t`.`id`, `customers`.`name` = `t`.`name`
insert into `customers` (`id`, `name`) values (?, ?) as `t` on duplicate key update `customers`.`name` = `t`.`name`
insert into `customers` (`id`, `name`) values (?, ?) as `t` on duplicate key update `customers`.`name` = `t`.`name`, `customers`.`email` = `customers`.`email`, `customers`.`id` = (`customers`.`id` + ?)
insert into `customers` (`id`, `name`) values (?, ?) on duplicate key update `customers`.`name` = case when `customers`.`active` = true then ? else `customers`.`name` end
insert into `customers` (`id`, `name`) values (?, ?) on duplicate key update `customers`.`name` = coalesce(`t`.`name`, `customers`.`name`)
-- Changes.deleteJoined
delete from `orders` using `orders`, `customers` where `customers`.`id` = `orders`.`buyer_id`
-- Changes.deletes
delete from `o` using `orders` as `o` where `o`.`id` = ?
delete from `orders` order by `orders`.`id` limit ?
delete from `orders` where (`orders`.`status` = ? or `orders`.`id` is null)
delete from `orders` where `orders`.`buyer_id` in (select `customers`.`id` from `customers`)
delete from `orders` where `orders`.`id` in (?)
delete from `orders` where `orders`.`id` in (?, ?)
delete from `orders` where `orders`.`id` in (select * from (select `orders`.`id` from `orders`) as `t`)
delete from `orders` where false
delete from `orders` where not exists (select * from (select 1 as `one` from `orders` as `x`) as `t`)
-- Changes.insertMany
insert into `orders` (`buyer_id`, `status`) values (?, ?)
insert into `orders` (`buyer_id`, `status`) values (?, ?), (?, ?)
-- Changes.insertMap
insert into `customers` (`name`) values (?)
insert into `orders` (`buyer_id`, `status`) values (?, ?)
update `orders` set `orders`.`buyer_id` = ?, `orders`.`status` = ? where `orders`.`id` = ?
-- Changes.insertRows
insert into `orders` (`buyer_id`, `status`) values (?, ?)
insert into `orders` (`buyer_id`, `status`) values (?, ?), (?, ?)
-- Changes.insertSelects
insert ignore into `customers` (`name`, `email`) select `customers`.`name`, ? from `customers` where `customers`.`id` = ?
insert into `customers` (`id`, `name`, `email`, `active`) select `customers`.`id`, `customers`.`name`, `customers`.`email`, `customers`.`active` from `customers`
insert into `customers` (`name`) select ? where not exists (select 1 as `one` from `customers`)
-- Changes.inserts
insert into `orders` (`buyer_id`) values (?), (?)
insert into `orders` (`buyer_id`, `placed_at`) values (?, ?)
insert into `orders` (`buyer_id`, `status`) values (?, ?)
insert into `orders` (`buyer_id`, `status`) values (?, lower(?))
insert into `orders` (`buyer_id`, `total`) values (?, (select * from (select max(`orders`.`total`) from `orders`) as `t`))
insert into `orders` (`id`, `buyer_id`, `status`, `total`, `placed_at`) values (?, ?, ?, ?, ?)
insert into `orders` values (default, default, default, default, default)
-- Changes.merged
merge into `customers` using (select 1 as `one`) on `customers`.`id` = ? when matched then update set `customers`.`name` = ? when not matched then insert (`id`, `name`) values (?, ?)
-- Changes.ofRecord
insert into `customers` (`name`, `email`) values (?, ?)
insert into `customers` (`name`, `email`) values (?, ?) on duplicate key update `customers`.`name` = ?, `customers`.`email` = ?
update `customers` set `customers`.`name` = ?, `customers`.`email` = ? where `customers`.`id` = ?
-- Changes.returned
insert into `orders` (`status`) values (?)
select * from `orders` where `orders`.`id` in (?)
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`placed_at` from `orders` where `orders`.`id` in (?)
select `orders`.`id`, `orders`.`status` as `s` from `orders` where `orders`.`id` in (?)
-- Changes.returnedByUpdate
delete from `orders` where `orders`.`id` = ?
update `orders` set `orders`.`status` = ? where `orders`.`id` = ?
-- Changes.truncated
truncate table `orders`
-- Changes.truncatedWithAll
truncate table `orders` cascade
truncate table `orders` restart identity cascade
-- Changes.updateJoined
update `orders` set `orders`.`status` = `customers`.`name` from `customers` where `customers`.`id` = `orders`.`buyer_id`
-- Changes.updatePart
update `orders` set `orders`.`total` = ? where `orders`.`id` = ?
update `orders` set `orders`.`total` = ?, `orders`.`buyer_id` = ? where `orders`.`id` = ?
update `orders` set `orders`.`total` = ?, `orders`.`status` = ? where `orders`.`id` = ?
update `orders` set `orders`.`total` = ?, `orders`.`status` = ?, `orders`.`buyer_id` = ? where `orders`.`id` = ?
-- Changes.updateQuery
delete from `orders` where `orders`.`id` = ?
insert into `orders` (`status`) values (?), (?)
update `orders` set `orders`.`total` = ? where `orders`.`id` = ?
update `orders` set `orders`.`total` = ?, `orders`.`status` = ? where `orders`.`id` = ?
-- Changes.updates
update `orders` as `o` set `o`.`status` = ? where `o`.`id` = ?
update `orders` set `orders`.`status` = ?
update `orders` set `orders`.`status` = ? where (`orders`.`id` in (?, ?) and `orders`.`status` <> ?)
update `orders` set `orders`.`status` = ? where `orders`.`id` = (select * from (select max(`orders`.`id`) from `orders`) as `t`)
update `orders` set `orders`.`status` = ? where `orders`.`id` in (select * from (select `orders`.`id` from `orders` where `orders`.`status` = ? limit ? for update skip locked) as `t`)
update `orders` set `orders`.`status` = ?, `orders`.`total` = ? where `orders`.`id` = ?
update `orders` set `orders`.`status` = case when `orders`.`id` = ? then ? else `orders`.`status` end where exists (select 1 as `one` from `customers` where `customers`.`id` = `orders`.`buyer_id`)
update `orders` set `orders`.`total` = (select sum(`order_lines`.`quantity`) from `order_lines` where `order_lines`.`order_id` = `orders`.`id`) where `orders`.`id` = ?
-- Changes.withoutField
insert into `orders` (`id`, `status`) values (?, ?) on duplicate key update `orders`.`status` = ?, `orders`.`buyer_id` = ?
insert into `orders` (`id`, `status`) values (?, null) on duplicate key update `orders`.`buyer_id` = ?
insert into `orders` (`status`, `buyer_id`) values (?, ?)
insert into `orders` (`status`, `buyer_id`) values (null, ?)
update `orders` set `orders`.`buyer_id` = ? where `orders`.`id` = ?
update `orders` set `orders`.`status` = ? where `orders`.`id` = ?
update `orders` set `orders`.`status` = ?, `orders`.`buyer_id` = ? where `orders`.`id` = ?
-- Records.batchOfQueries
delete from `customers`
delete from `orders`
delete from `orders` where `orders`.`id` = 1
delete from a
delete from a where id = ?
delete from b
insert into `orders` (`buyer_id`, `status`) values (?, ?)
-- Records.batches
delete from `orders` where `orders`.`id` = ?
insert into `orders` (`status`) values (?)
insert into `orders` values (default, default, default, default, default)
update `orders` set `orders`.`id` = ?, `orders`.`status` = ? where `orders`.`id` = ?
-- Records.executed
delete from `customers` where `customers`.`id` = ?
delete from `customers` where `customers`.`name` = ?
insert into `customers` (`id`, `name`) values (?, ?)
update `customers` set `customers`.`id` = ?, `customers`.`name` = ? where `customers`.`id` = ?
update `customers` set `customers`.`id` = ?, `customers`.`name` = ? where `customers`.`name` = ?
-- Records.inserted
insert into `customers` (`name`) values (?)
update `customers` set `customers`.`email` = ? where `customers`.`id` = ?
-- Records.insertedWithId
insert into `customers` (`id`, `name`) values (?, ?)
-- Records.insertedWithNothing
insert into `customers` values (default, default, default, default)
-- Records.merged
insert into `customers` (`id`, `name`) values (?, ?) as `t` on duplicate key update `customers`.`id` = `t`.`id`, `customers`.`name` = `t`.`name`
-- Records.nested
delete from `customers`
delete from `orders` where `orders`.`id` = ?
select 1 as `one`
-- Records.ofObject
insert into `customers` (`email`) values (?)
insert into `customers` (`name`, `email`) values (?, ?)
-- Records.taken
insert into `orders` (`buyer_id`) values (?)
insert into `orders` (`buyer_id`, `status`) values (?, ?)
insert into `orders` (`status`) values (?)
-- Records.updated
delete from `customers` where `customers`.`id` = ?
select `customers`.`id`, `customers`.`name`, `customers`.`email`, `customers`.`active` from `customers` where `customers`.`id` = ?
update `customers` set `customers`.`id` = ?, `customers`.`name` = ? where `customers`.`id` = ?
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
select a, b as `c` from x as `y` join z on y.id = z.id
select count(*) from f(?) as `g`
select count(*) from orders where (status = 'a') group by status order by status desc
-- Texts.put
select * from orders where 1 = 1
select * from orders where 1 = 1 and status = ?
-- Texts.sent
delete from `orders`
delete from orders where status = ?
select * from orders where id = ?
select * from orders where id = ? and status = ?
select 1
select `orders`.`id` from `orders`
select count(*) from orders
set x = 1
update orders set status = 'it''s ?' where id = ?
-- Kinds.all
select `depot`.`boxes`.`shelf` from `depot`.`boxes`
select `depot`.`boxes`.`shelf`, `depot`.`boxes`.`place`, `depot`.`boxes`.`full` from `depot`.`boxes`
select `depot`.`parcels`.`id`, `depot`.`parcels`.`shelf`, `depot`.`parcels`.`place`, `depot`.`parcels`.`label`, `depot`.`parcels`.`note`, `depot`.`parcels`.`weight`, `depot`.`parcels`.`height`, `depot`.`parcels`.`price`, `depot`.`parcels`.`sent_on`, `depot`.`parcels`.`sent_from`, `depot`.`parcels`.`sent_at`, `depot`.`parcels`.`created_at`, `depot`.`parcels`.`content`, `depot`.`parcels`.`extra`, `depot`.`parcels`.`status`, `depot`.`parcels`.`fragile`, `depot`.`parcels`.`picture` from `depot`.`parcels` where `depot`.`parcels`.`id` = ?
select count(*) from `depot`.`boxes`
-- Kinds.along
select `depot`.`parcels`.`id` from `depot`.`parcels` left outer join `depot`.`boxes` as `alias_20685746` on (`depot`.`parcels`.`shelf` = `alias_20685746`.`shelf` and `depot`.`parcels`.`place` = `alias_20685746`.`place`) where `alias_20685746`.`place` = ?
select `depot`.`parcels`.`id`, `alias_20685746`.`full` from (`depot`.`parcels` left outer join `depot`.`boxes` as `alias_20685746` on (`depot`.`parcels`.`shelf` = `alias_20685746`.`shelf` and `depot`.`parcels`.`place` = `alias_20685746`.`place`)) where `alias_20685746`.`place` = ?
-- Kinds.byKey
select `depot`.`parcels`.`id` from `depot`.`parcels` join `depot`.`boxes` on (`depot`.`parcels`.`shelf` = `depot`.`boxes`.`shelf` and `depot`.`parcels`.`place` = `depot`.`boxes`.`place`)
-- Kinds.casts
select cast(`depot`.`parcels`.`status` as char), cast(`depot`.`parcels`.`id` as char), cast(`depot`.`parcels`.`created_at` as date), cast(`depot`.`parcels`.`content` as char), lower(cast(`depot`.`parcels`.`status` as char)), ?, ?, ?, ?, cast(`depot`.`parcels`.`content` as json), cast(`depot`.`parcels`.`label` as char), cast(`depot`.`parcels`.`label` as timestamp with time zone), 'sent', (`depot`.`parcels`.`weight` * ?), 1.5E0 from `depot`.`parcels`
-- Kinds.compared
select `depot`.`parcels`.`id` from `depot`.`parcels` where (`depot`.`parcels`.`label` = ? and `depot`.`parcels`.`weight` > ? and `depot`.`parcels`.`height` < ? and `depot`.`parcels`.`price` >= ? and `depot`.`parcels`.`sent_on` = ? and `depot`.`parcels`.`sent_from` > ? and `depot`.`parcels`.`sent_at` < ? and `depot`.`parcels`.`created_at` between ? and ? and `depot`.`parcels`.`content` = ? and `depot`.`parcels`.`status` = ? and `depot`.`parcels`.`status` in (?, ?) and `depot`.`parcels`.`fragile` = ? and `depot`.`parcels`.`note` like ? and `depot`.`parcels`.`id` in (?, ?) and `depot`.`parcels`.`status` <> ? and `depot`.`parcels`.`status` = 'sent')
-- Kinds.deleted
delete from `depot`.`parcels` where `depot`.`parcels`.`created_at` < ?
-- Kinds.enumByName
insert into log (status) values (?)
select 1 as `one` from log where (status = ? and not exists (select 1 as `one` from `depot`.`boxes`))
-- Kinds.inText
select '00000000-0000-0000-0000-000000000001', timestamp with time zone '2026-01-02 03:04:00+00:00' from `depot`.`parcels`
-- Kinds.inserted
insert into `depot`.`parcels` (`id`, `label`, `note`, `weight`, `height`, `price`, `sent_on`, `sent_from`, `sent_at`, `created_at`, `content`, `extra`, `status`, `fragile`, `picture`) values (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
insert into `depot`.`parcels` (`label`, `created_at`) values (?, cast(current_timestamp() as timestamp with time zone)) as `t` on duplicate key update `depot`.`parcels`.`created_at` = cast(current_timestamp() as timestamp with time zone), `depot`.`parcels`.`note` = `depot`.`parcels`.`note`
-- Kinds.multisets
select `depot`.`parcels`.`id`, `depot`.`parcels`.`shelf` as `at.shelf`, `depot`.`parcels`.`place` as `at.place` from `depot`.`parcels`
set @t = @@group_concat_max_len; set @@group_concat_max_len = 4294967295; select `depot`.`parcels`.`id`, (select coalesce(json_merge_preserve('[]', concat('[', group_concat(json_array(t.`v0`, t.`v1`) separator ','), ']')), json_array()) from (select `depot`.`boxes`.`shelf` as `v0`, `depot`.`boxes`.`place` as `v1` from `depot`.`boxes` where `depot`.`boxes`.`shelf` = `depot`.`parcels`.`shelf`) as t) as `boxes` from `depot`.`parcels`; set @@group_concat_max_len = @t;
-- Kinds.renamed
select `p`.`id` from `depot`.`parcels` as `p` join `depot`.`boxes` on `depot`.`boxes`.`shelf` = `p`.`shelf`
select `p`.`id`, `p`.`shelf`, `p`.`place`, `p`.`label`, `p`.`note`, `p`.`weight`, `p`.`height`, `p`.`price`, `p`.`sent_on`, `p`.`sent_from`, `p`.`sent_at`, `p`.`created_at`, `p`.`content`, `p`.`extra`, `p`.`status`, `p`.`fragile`, `p`.`picture` from `depot`.`parcels` as `p` where `p`.`label` = ?
select `q`.`id` from `depot`.`parcels` as `q`
-- Kinds.stored
delete from `depot`.`boxes` where (`depot`.`boxes`.`shelf` = ? and `depot`.`boxes`.`place` = ?)
insert into `depot`.`boxes` (`shelf`, `place`) values (?, ?)
insert into `depot`.`parcels` (`label`, `created_at`) values (?, ?)
update `depot`.`boxes` set `depot`.`boxes`.`full` = ? where (`depot`.`boxes`.`shelf` = ? and `depot`.`boxes`.`place` = ?)
-- Kinds.times
select `depot`.`parcels`.`id` from `depot`.`parcels` where (`depot`.`parcels`.`created_at` < cast(current_timestamp() as timestamp with time zone) and `depot`.`parcels`.`sent_at` > current_timestamp() and `depot`.`parcels`.`sent_on` = current_date() and `depot`.`parcels`.`created_at` > now() - interval '1 day' and `depot`.`parcels`.`sent_at` > date_add(current_timestamp(), interval -? day))
-- Kinds.untyped
select * from t where a = ? and b = ? and c = ? and d = ?
select a from t where (a = ? and b > ? and c = ? and d = ? and e = ? and f = ? and `g` < ? and h = ?)
-- Kinds.updated
update `depot`.`parcels` set `depot`.`parcels`.`sent_at` = ?, `depot`.`parcels`.`status` = ?, `depot`.`parcels`.`content` = ?, `depot`.`parcels`.`weight` = (`depot`.`parcels`.`weight` + ?), `depot`.`parcels`.`created_at` = ? where `depot`.`parcels`.`id` = ?
