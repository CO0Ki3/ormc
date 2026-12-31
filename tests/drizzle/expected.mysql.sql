-- shapes.aggregates
select count(*), count(`note`), count(distinct `buyer_id`), sum(`total`), avg(`total`), min(`placed_at`), max(`placed_at`) from `orders`
-- shapes.all
select `id`, `buyer_id`, `status`, `total`, `note`, `placed_at`, `deleted_at` from `orders`
-- shapes.andInOr
select `id` from `orders` where ((`orders`.`status` = ? and `orders`.`deleted_at` is null) or `orders`.`id` = ?)
-- shapes.byId
select `id`, `buyer_id`, `status`, `total`, `note`, `placed_at`, `deleted_at` from `orders` where `orders`.`id` = ? limit ?
-- shapes.columns
select `id`, `full_name` from `customers`
-- shapes.columnsWithoutOne
select `id`, `full_name`, `active`, `referred_by_id`, `created_at` from `customers`
-- shapes.compareWithSubquery
select `id` from `orders` where `orders`.`total` = ((select max(`total`) from `orders`))
-- shapes.comparisons
select `id` from `order_lines` where (`order_lines`.`sku` <> ? and `order_lines`.`quantity` > ? and `order_lines`.`quantity` >= ? and `order_lines`.`unit_price` < ? and `order_lines`.`unit_price` <= ?)
-- shapes.countInColumns
select `id`, (select count(*) from `orders` where `orders`.`buyer_id` = `customers`.`id`) from `customers`
-- shapes.countedRows
select count(*) as count from `orders` where `orders`.`status` = ?
-- shapes.dates
select `id` from `orders` where `orders`.`placed_at` >= ?
-- shapes.distinct
select distinct `sku` from `order_lines`
-- shapes.emptyAnd
select `id` from `orders`
-- shapes.existing
select `id` from `orders` where (exists (select 1 from `order_lines` where `order_lines`.`order_id` = `orders`.`id`) and not exists (select `order_id`, `tag_id` from `order_tags` where `order_tags`.`order_id` = `orders`.`id`))
-- shapes.firstPage
select `id` from `orders` limit ?
-- shapes.fromSubquery
select `customers`.`full_name`, `total` from `customers` inner join (select `buyer_id`, sum(`total`) as `total` from `orders` group by `orders`.`buyer_id`) `spent` on `spent`.`buyer_id` = `customers`.`id` where `total` is not null
-- shapes.grouped
select `buyer_id`, count(*) from `orders` group by `orders`.`buyer_id` having count(*) > ? order by count(*) desc
-- shapes.groupedByTwo
select `sku`, `order_id`, sum(`quantity` * `unit_price`) from `order_lines` group by `order_lines`.`sku`, `order_lines`.`order_id` having sum(`order_lines`.`quantity` * `order_lines`.`unit_price`) > ? order by sum(`order_lines`.`quantity` * `order_lines`.`unit_price`) desc
-- shapes.inSubquery
select `id` from `orders` where `orders`.`buyer_id` in (select `id` from `customers` where `customers`.`active` = ?)
-- shapes.innerJoin
select `orders`.`id`, `customers`.`full_name` from `orders` inner join `customers` on `orders`.`buyer_id` = `customers`.`id` where `customers`.`active` = ?
-- shapes.insertGenerated
insert into `reviews` (`id`, `order_id`, `stars`, `hidden`, `slug`, `updated_at`) values (default, ?, ?, default, ?, default)
-- shapes.insertMany
insert into `order_lines` (`id`, `order_id`, `sku`, `quantity`, `unit_price`) values (default, ?, ?, ?, ?), (default, ?, ?, ?, ?)
-- shapes.insertOne
insert into `customers` (`id`, `full_name`, `email`, `active`, `referred_by_id`, `created_at`) values (default, ?, ?, default, default, default)
-- shapes.insertSelect
insert into `order_tags` (`order_id`, `tag_id`) select `id`, 1 as `tag_id` from `orders`
-- shapes.joinWithTwoConditions
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`note`, `orders`.`placed_at`, `orders`.`deleted_at`, `order_lines`.`sku`, `order_lines`.`quantity` from `orders` left join `order_lines` on (`order_lines`.`order_id` = `orders`.`id` and `order_lines`.`quantity` > ?)
-- shapes.leftJoinAllColumns
select `orders`.`id`, `orders`.`buyer_id`, `orders`.`status`, `orders`.`total`, `orders`.`note`, `orders`.`placed_at`, `orders`.`deleted_at`, `customers`.`id`, `customers`.`full_name`, `customers`.`email`, `customers`.`active`, `customers`.`referred_by_id`, `customers`.`created_at` from `orders` left join `customers` on `orders`.`buyer_id` = `customers`.`id`
-- shapes.lists
select `id` from `orders` where (`orders`.`status` in (?, ?) and `orders`.`id` not in (?, ?))
-- shapes.manyToMany
select `orders`.`id`, `tags`.`label` from `orders` inner join `order_tags` on `order_tags`.`order_id` = `orders`.`id` inner join `tags` on `order_tags`.`tag_id` = `tags`.`id` where `tags`.`label` = ?
-- shapes.namesFromKeys
select `id`, `label`, `sortKey` from `tags` order by `tags`.`sortKey`
-- shapes.namesInSnakeCase
select `id`, `label`, `sort_key` from `tags` order by `tags`.`sort_key`
-- shapes.negations
select `id` from `orders` where (not `orders`.`id` = ? and not (`orders`.`id` = ? and `orders`.`note` is null) and not `orders`.`note` is null)
-- shapes.oneConditionInAndOr
select `id` from `orders` where `orders`.`id` = ?
-- shapes.orInAnd
select `id` from `orders` where ((`orders`.`status` = ? or `orders`.`status` = ?) and `orders`.`note` is not null)
-- shapes.otherSchema
select `id`, `status` from `archive`.`orders` where `archive`.`orders`.`status` = ?
-- shapes.page
select `id` from `orders` order by `orders`.`id` desc limit ? offset ?
-- shapes.plainSql
select `orders`.`id`, count(*) from `orders` where `orders`.`id` = ? group by 1
-- shapes.ranges
select `id` from `orders` where (`orders`.`id` between ? and ? and `orders`.`id` not between ? and ?)
-- shapes.relationsAll
select `id`, `full_name`, `email`, `active`, `referred_by_id`, `created_at` from `customers` `customers`
-- shapes.relationsColumns
select `id`, `full_name` from `customers` `customers` where `customers`.`active` = ? order by `customers`.`created_at` desc limit ? offset ?
-- shapes.relationsFirst
select `id`, `full_name`, `email`, `active`, `referred_by_id`, `created_at` from `customers` `customers` where `customers`.`id` = ? limit ?
-- shapes.relationsMany
select `orders`.`id`, `orders`.`status`, `orders_lines`.`data` as `lines` from `orders` `orders` left join lateral (select coalesce(json_arrayagg(json_array(`orders_lines`.`sku`)), json_array()) as `data` from (select *, row_number() over (order by `orders_lines`.`id` asc) from `order_lines` `orders_lines` where (`orders_lines`.`order_id` = `orders`.`id` and `orders_lines`.`quantity` > ?) limit ?) `orders_lines`) `orders_lines` on true where `orders`.`id` = ? limit ?
-- shapes.relationsNested
select `customers`.`id`, `customers_orders`.`data` as `orders` from `customers` `customers` left join lateral (select coalesce(json_arrayagg(json_array(`customers_orders`.`id`, `customers_orders_tags`.`data`)), json_array()) as `data` from `orders` `customers_orders` left join lateral (select coalesce(json_arrayagg(json_array(`customers_orders_tags_tag`.`data`)), json_array()) as `data` from `order_tags` `customers_orders_tags` left join lateral (select json_array(`customers_orders_tags_tag`.`id`, `customers_orders_tags_tag`.`label`, `customers_orders_tags_tag`.`sortKey`) as `data` from (select * from `tags` `customers_orders_tags_tag` where `customers_orders_tags_tag`.`id` = `customers_orders_tags`.`tag_id` limit ?) `customers_orders_tags_tag`) `customers_orders_tags_tag` on true where `customers_orders_tags`.`order_id` = `customers_orders`.`id`) `customers_orders_tags` on true where `customers_orders`.`buyer_id` = `customers`.`id`) `customers_orders` on true
-- shapes.relationsOne
select `orders`.`id`, `orders_buyer`.`data` as `buyer` from `orders` `orders` left join lateral (select json_array(`orders_buyer`.`full_name`) as `data` from (select * from `customers` `orders_buyer` where `orders_buyer`.`id` = `orders`.`buyer_id` limit ?) `orders_buyer`) `orders_buyer` on true
-- shapes.relationsWithoutColumns
select `id`, `full_name`, `active`, `referred_by_id`, upper(`full_name`) as `shout` from `customers` `customers`
-- shapes.remove
delete from `order_lines` where (`order_lines`.`order_id` = ? and `order_lines`.`sku` = ?)
-- shapes.removeAll
delete from `order_tags`
-- shapes.rightJoin
select `orders`.`id` from `orders` right join `customers` on `orders`.`buyer_id` = `customers`.`id`
-- shapes.selfJoin
select `customers`.`full_name`, `referrer`.`full_name` from `customers` left join `customers` `referrer` on `customers`.`referred_by_id` = `referrer`.`id`
-- shapes.sorted
select `id` from `orders` order by `orders`.`placed_at` desc, `orders`.`id` asc, `orders`.`status`
-- shapes.sqlInColumns
select upper(`full_name`), case when `active` then ? else 'b' end as `kind` from `customers` order by kind
-- shapes.sqlInWhere
select `id` from `customers` where (lower(`customers`.`email`) = ? and `customers`.`active` = ?)
-- shapes.sqlParts
select `id` from `customers` where `full_name` <> 'x' and id in (?, ?)
-- shapes.sqlWithOr
select `id` from `customers` where (`customers`.`active` = ? and `customers`.`id` = 1 or `customers`.`id` = 2)
-- shapes.texts
select `id` from `customers` where (`customers`.`full_name` like ? and `customers`.`email` not like ?)
-- shapes.transaction
delete from `order_lines` where `order_lines`.`order_id` = ?
delete from `orders` where `orders`.`id` = ?
-- shapes.twoColumns
select `id` from `order_lines` where `order_lines`.`quantity` = `order_lines`.`unit_price`
-- shapes.unionAll
(select `id` from `orders`) union all (select `id` from `tags`)
-- shapes.unions
(select `id` from `orders` where `orders`.`id` = ?) union (select `id` from `customers`) order by id asc  limit ?
-- shapes.update
update `orders` set `status` = ?, `note` = ? where `orders`.`id` = ?
-- shapes.updateAll
update `customers` set `active` = ?
-- shapes.updateGenerated
update `reviews` set `hidden` = ?, `updated_at` = ? where `reviews`.`id` = ?
-- shapes.updateWithSql
update `order_lines` set `quantity` = `order_lines`.`quantity` + 1, `unit_price` = ? where `order_lines`.`id` = ?
-- shapes.view
select `id`, `buyer_id`, `status`, `total`, `note`, `placed_at`, `deleted_at` from `live_orders` where `live_orders`.`status` = ?
-- shapes.viewJoined
select `live_orders`.`id`, `buyers`.`full_name`, `spent` from `live_orders` inner join `buyers` on `buyers`.`id` = `live_orders`.`buyer_id`
-- shapes.viewWithNames
select `id`, `full_name`, `spent` from `buyers` where `spent` > ? order by `buyers`.`full_name`
-- shapes.withQuery
with `paid` as (select `id`, `buyer_id`, `status`, `total`, `note`, `placed_at`, `deleted_at` from `orders` where `orders`.`status` = ?) select `id`, `buyer_id` from `paid` where `paid`.`id` > ?
-- search.after
select `id` from `orders` where (`orders`.`deleted_at` is null and `orders`.`id` < ?) order by `orders`.`id` desc limit ?
select `id` from `orders` where `orders`.`deleted_at` is null order by `orders`.`id` desc limit ?
-- search.anyColumn
select `id` from `customers` limit ?
select `id` from `customers` where (`customers`.`full_name` like ? or `customers`.`email` like ?) limit ?
-- search.anyOf
select `id` from `customers` where (`customers`.`active` = ? and (`customers`.`full_name` = ? or `customers`.`email` = ?))
select `id` from `customers` where (`customers`.`active` = ? and `customers`.`email` = ?)
select `id` from `customers` where (`customers`.`active` = ? and `customers`.`full_name` = ?)
select `id` from `customers` where `customers`.`active` = ?
-- search.byKind
select `id` from `orders`
select `id` from `orders` where `orders`.`deleted_at` is null
select `id` from `orders` where `orders`.`status` = ?
-- search.changedInPlace
select `id` from `orders`
select `id` from `orders` limit ?
select `id` from `orders` where `orders`.`status` = ?
select `id` from `orders` where `orders`.`status` = ? limit ?
-- search.columnsIf
select `id` from `orders`
select `id`, `note` from `orders`
-- search.dynamicJoin
select `id` from `orders`
select `id` from `orders` where `orders`.`id` >= ?
select `orders`.`id` from `orders` inner join `customers` on `orders`.`buyer_id` = `customers`.`id` where `customers`.`full_name` = ?
select `orders`.`id` from `orders` inner join `customers` on `orders`.`buyer_id` = `customers`.`id` where `orders`.`id` >= ?
-- search.existsIf
select `id` from `orders`
select `id` from `orders` where exists (select `id` from `order_lines` where (`order_lines`.`order_id` = `orders`.`id` and `order_lines`.`sku` = ?))
-- search.filtered
select `id` from `customers` where (`customers`.`email` = ? and `customers`.`active` = ?)
select `id` from `customers` where (`customers`.`full_name` = ? and `customers`.`active` = ?)
select `id` from `customers` where (`customers`.`full_name` = ? and `customers`.`email` = ? and `customers`.`active` = ?)
select `id` from `customers` where `customers`.`active` = ?
-- search.helpers
select `orders`.`id` from `orders` inner join `customers` on `orders`.`buyer_id` = `customers`.`id`
select `orders`.`id` from `orders` inner join `customers` on `orders`.`buyer_id` = `customers`.`id` where (`customers`.`full_name` like ? and `orders`.`deleted_at` is null)
select `orders`.`id` from `orders` inner join `customers` on `orders`.`buyer_id` = `customers`.`id` where (`customers`.`full_name` like ? and `orders`.`status` = ? and `orders`.`deleted_at` is null)
select `orders`.`id` from `orders` inner join `customers` on `orders`.`buyer_id` = `customers`.`id` where (`customers`.`full_name` like ? and `orders`.`status` = ?)
select `orders`.`id` from `orders` inner join `customers` on `orders`.`buyer_id` = `customers`.`id` where (`orders`.`status` = ? and `orders`.`deleted_at` is null)
select `orders`.`id` from `orders` inner join `customers` on `orders`.`buyer_id` = `customers`.`id` where `customers`.`full_name` like ?
select `orders`.`id` from `orders` inner join `customers` on `orders`.`buyer_id` = `customers`.`id` where `orders`.`deleted_at` is null
select `orders`.`id` from `orders` inner join `customers` on `orders`.`buyer_id` = `customers`.`id` where `orders`.`status` = ?
-- search.insertAll
insert into `order_lines` (`id`, `order_id`, `sku`, `quantity`, `unit_price`) values (default, ?, ?, ?, ?)
insert into `order_lines` (`id`, `order_id`, `sku`, `quantity`, `unit_price`) values (default, ?, ?, ?, ?), (default, ?, ?, ?, ?)
-- search.insertOptional
insert into `orders` (`id`, `buyer_id`, `status`, `total`, `note`, `placed_at`, `deleted_at`) values (default, ?, default, default, ?, default, default)
insert into `orders` (`id`, `buyer_id`, `status`, `total`, `note`, `placed_at`, `deleted_at`) values (default, ?, default, default, default, default, default)
-- search.kindOfSize
select `id` from `orders` order by id asc limit ?
select `id` from `orders` order by id desc limit ?
-- search.list
select `id` from `orders` where `orders`.`id` in (?)
select `id` from `orders` where `orders`.`id` in (?, ?)
select `id` from `orders` where false
-- search.listIfAny
select `id` from `orders` where `orders`.`id` in (?)
select `id` from `orders` where `orders`.`id` in (?, ?)
-- search.loop
select `id` from `customers`
select `id` from `customers` where ((`customers`.`full_name` like ? or `customers`.`email` like ?) or (`customers`.`full_name` like ? or `customers`.`email` like ?))
select `id` from `customers` where (`customers`.`full_name` like ? or `customers`.`email` like ?)
-- search.oneOrMore
select `id` from `orders`
select `id` from `orders` where (`orders`.`status` = ? or `orders`.`id` > ?)
select `id` from `orders` where `orders`.`id` > ?
select `id` from `orders` where `orders`.`status` = ?
-- search.pages
select `id` from `orders` order by `orders`.`id` asc limit ?
select `id` from `orders` order by `orders`.`id` asc limit ? offset ?
select `id` from `orders` where `orders`.`status` = ? order by `orders`.`id` asc limit ?
select `id` from `orders` where `orders`.`status` = ? order by `orders`.`id` asc limit ? offset ?
select count(*) from `orders`
select count(*) from `orders` where `orders`.`status` = ?
-- search.pushed
select `orders`.`id` from `orders` inner join `customers` on `orders`.`buyer_id` = `customers`.`id`
select `orders`.`id` from `orders` inner join `customers` on `orders`.`buyer_id` = `customers`.`id` where (`customers`.`full_name` like ? and `orders`.`status` = ?)
select `orders`.`id` from `orders` inner join `customers` on `orders`.`buyer_id` = `customers`.`id` where `customers`.`full_name` like ?
select `orders`.`id` from `orders` inner join `customers` on `orders`.`buyer_id` = `customers`.`id` where `orders`.`status` = ?
-- search.pushedAfterFirst
select `id` from `orders` where (`orders`.`deleted_at` is null and `orders`.`id` >= ?) order by `orders`.`id` desc
select `id` from `orders` where (`orders`.`deleted_at` is null and `orders`.`status` = ? and `orders`.`id` >= ?) order by `orders`.`id` desc
select `id` from `orders` where (`orders`.`deleted_at` is null and `orders`.`status` = ?) order by `orders`.`id` desc
select `id` from `orders` where `orders`.`deleted_at` is null order by `orders`.`id` desc
-- search.pushedOrNothing
select `id` from `customers`
select `id` from `customers` where (`customers`.`full_name` = ? and `customers`.`email` = ?)
select `id` from `customers` where `customers`.`email` = ?
select `id` from `customers` where `customers`.`full_name` = ?
-- search.range
select `id` from `orders`
select `id` from `orders` where (`orders`.`id` >= ? and `orders`.`id` <= ?)
select `id` from `orders` where `orders`.`id` <= ?
select `id` from `orders` where `orders`.`id` >= ?
-- search.reassigned
select `id` from `customers` where ((`customers`.`active` = ? and `customers`.`full_name` = ?) or `customers`.`email` = ?)
select `id` from `customers` where (`customers`.`active` = ? and `customers`.`full_name` = ?)
select `id` from `customers` where (`customers`.`active` = ? or `customers`.`email` = ?)
select `id` from `customers` where `customers`.`active` = ?
-- search.relationsIf
select `id` from `orders` `orders`
select `id` from `orders` `orders` where `orders`.`status` = ?
select `orders`.`id`, `orders_lines`.`data` as `lines` from `orders` `orders` left join lateral (select coalesce(json_arrayagg(json_array(`orders_lines`.`sku`)), json_array()) as `data` from `order_lines` `orders_lines` where `orders_lines`.`order_id` = `orders`.`id`) `orders_lines` on true
select `orders`.`id`, `orders_lines`.`data` as `lines` from `orders` `orders` left join lateral (select coalesce(json_arrayagg(json_array(`orders_lines`.`sku`)), json_array()) as `data` from `order_lines` `orders_lines` where `orders_lines`.`order_id` = `orders`.`id`) `orders_lines` on true where `orders`.`status` = ?
-- search.relationsWhere
select `id` from `orders` `orders`
select `id` from `orders` `orders` where (`orders`.`status` = ? and `orders`.`id` >= ?)
select `id` from `orders` `orders` where `orders`.`id` >= ?
select `id` from `orders` `orders` where `orders`.`status` = ?
-- search.removeEach
delete from `orders` where `orders`.`id` = ?
-- search.removeIf
delete from `orders` where `orders`.`id` = ?
update `orders` set `deleted_at` = ? where `orders`.`id` = ?
-- search.shortCircuit
select `orders`.`id` from `orders` inner join `customers` on `orders`.`buyer_id` = `customers`.`id` where (`orders`.`deleted_at` is null and `customers`.`active` = ?)
select `orders`.`id` from `orders` inner join `customers` on `orders`.`buyer_id` = `customers`.`id` where (`orders`.`deleted_at` is null and `orders`.`status` = ? and `customers`.`active` = ?)
select `orders`.`id` from `orders` inner join `customers` on `orders`.`buyer_id` = `customers`.`id` where (`orders`.`deleted_at` is null and `orders`.`status` = ?)
select `orders`.`id` from `orders` inner join `customers` on `orders`.`buyer_id` = `customers`.`id` where `orders`.`deleted_at` is null
-- search.sortedBy
select `id` from `customers` order by `customers`.`created_at` asc
select `id` from `customers` order by `customers`.`created_at` desc
select `id` from `customers` order by `customers`.`full_name` asc
select `id` from `customers` order by `customers`.`full_name` desc
-- search.sortedByMany
select `id` from `customers`
select `id` from `customers` order by `customers`.`full_name` asc, `customers`.`id` desc
select `id` from `customers` order by `customers`.`id` desc
-- search.sortedByMap
select `id` from `customers` order by `customers`.`created_at` asc, `customers`.`id` asc
select `id` from `customers` order by `customers`.`created_at` desc, `customers`.`id` asc
select `id` from `customers` order by `customers`.`full_name` asc, `customers`.`id` asc
select `id` from `customers` order by `customers`.`full_name` desc, `customers`.`id` asc
-- search.sqlJoined
select 1 from `customers`
select 1 from `customers` where `customers`.`email` = ?
select 1 from `customers` where `customers`.`full_name` = ?
select 1 from `customers` where `customers`.`full_name` = ? and `customers`.`email` = ?
-- search.sqlList
select `id` from `orders` where `orders`.`id` in ()
select `id` from `orders` where `orders`.`id` in (?)
select `id` from `orders` where `orders`.`id` in (?, ?)
-- search.sqlPiece
select count(*) from `orders`
select count(*) from `orders` where `orders`.`status` = ?
-- search.steps
update `orders` set `note` = ? where `orders`.`id` = ?
update `orders` set `status` = ? where `orders`.`id` = ?
-- search.ternaries
select `orders`.`id` from `orders` inner join `customers` on `orders`.`buyer_id` = `customers`.`id`
select `orders`.`id` from `orders` inner join `customers` on `orders`.`buyer_id` = `customers`.`id` where (`customers`.`full_name` like ? and `orders`.`status` = ?)
select `orders`.`id` from `orders` inner join `customers` on `orders`.`buyer_id` = `customers`.`id` where `customers`.`full_name` like ?
select `orders`.`id` from `orders` inner join `customers` on `orders`.`buyer_id` = `customers`.`id` where `orders`.`status` = ?
-- search.updateChanges
update `reviews` set `hidden` = ?, `updated_at` = ? where `reviews`.`id` = ?
update `reviews` set `stars` = ?, `hidden` = ?, `updated_at` = ? where `reviews`.`id` = ?
update `reviews` set `stars` = ?, `updated_at` = ? where `reviews`.`id` = ?
-- search.updateGiven
update `customers` set `email` = ? where `customers`.`id` = ?
update `customers` set `full_name` = ? where `customers`.`id` = ?
update `customers` set `full_name` = ?, `email` = ? where `customers`.`id` = ?
-- search.updateSpread
update `customers` set `email` = ? where `customers`.`id` = ?
update `customers` set `email` = ?, `active` = ? where `customers`.`id` = ?
update `customers` set `full_name` = ?, `email` = ? where `customers`.`id` = ?
update `customers` set `full_name` = ?, `email` = ?, `active` = ? where `customers`.`id` = ?
-- search.wholeWhere
select `id` from `orders`
select `id` from `orders` where `orders`.`status` = ?
-- search.words
select `id` from `customers` where (`customers`.`active` = ? and `customers`.`full_name` like ? and `customers`.`full_name` like ?)
select `id` from `customers` where (`customers`.`active` = ? and `customers`.`full_name` like ?)
select `id` from `customers` where `customers`.`active` = ?
-- state.appended
select `customers`.`id` from `customers` where true
select `customers`.`id` from `customers` where true and `customers`.`active`
select `customers`.`id` from `customers` where true and `customers`.`active` and `customers`.`full_name` = ?
select `customers`.`id` from `customers` where true and `customers`.`full_name` = ?
-- state.appendedLater
select count(*) from `customers`
select count(*) from `customers` where `customers`.`full_name` = ?
-- state.caught
delete from `orders` where `orders`.`id` = ?
update `orders` set `note` = ? where `orders`.`id` = ?
-- state.filtersByName
select `id` from `orders` where (`orders`.`deleted_at` is null and `orders`.`id` <= ? and `orders`.`id` in (select `order_id` from `reviews` where `reviews`.`stars` = ?))
select `id` from `orders` where (`orders`.`deleted_at` is null and `orders`.`id` <= ?)
select `id` from `orders` where (`orders`.`deleted_at` is null and `orders`.`id` >= ? and `orders`.`id` <= ? and `orders`.`id` in (select `order_id` from `reviews` where `reviews`.`stars` = ?))
select `id` from `orders` where (`orders`.`deleted_at` is null and `orders`.`id` >= ? and `orders`.`id` <= ?)
select `id` from `orders` where (`orders`.`deleted_at` is null and `orders`.`id` >= ? and `orders`.`id` in (select `order_id` from `reviews` where `reviews`.`stars` = ?))
select `id` from `orders` where (`orders`.`deleted_at` is null and `orders`.`id` >= ?)
select `id` from `orders` where (`orders`.`deleted_at` is null and `orders`.`id` in (select `order_id` from `reviews` where `reviews`.`stars` = ?))
select `id` from `orders` where `orders`.`deleted_at` is null
-- state.firstRound
delete from `orders` where `orders`.`note` is null
update `orders` set `note` = ? where `orders`.`id` = ?
-- state.lastBefore
update `orders` set `buyer_id` = ? where `orders`.`id` = ?
-- state.memberOfState
delete from `orders` where `orders`.`id` = ?
-- state.methodByName
select `id` from `orders` `orders` where `orders`.`id` = ?
select `id` from `orders` `orders` where `orders`.`id` = ? limit ?
-- state.offsets
select `id` from `orders` order by `orders`.`id` limit ?
select `id` from `orders` order by `orders`.`id` limit ? offset ?
-- state.pagesByCursor
select `id` from `orders` where (`orders`.`deleted_at` is null and `orders`.`id` > ?) order by `orders`.`id` limit ?
select `id` from `orders` where `orders`.`deleted_at` is null order by `orders`.`id` limit ?
-- state.pagesFromNull
select `id` from `orders` limit ?
select `id` from `orders` where `orders`.`id` > ? limit ?
-- state.questionsAboutOneList
delete from `orders` where `orders`.`id` = ?
select `id` from `orders` order by `orders`.`id` desc
-- state.rejected
delete from `customers` where `customers`.`id` = ?
delete from `orders` where `orders`.`id` = ?
update `orders` set `note` = ? where `orders`.`id` = ?
-- state.stateOfCallback
delete from `orders` where `orders`.`id` = ?
delete from `orders` where `orders`.`note` is null
-- state.transactionInTransaction
delete from `orders` where `orders`.`id` = ?
delete from `reviews` where `reviews`.`order_id` = ?
-- state.undefinedForAnOperator
select `id` from `customers` where (`customers`.`full_name` <> ? and `customers`.`id` = ?)
select `id` from `customers` where `customers`.`full_name` = ?
select `id` from `customers` where `customers`.`full_name` between ? and ?
select `id` from `customers` where `customers`.`full_name` in (?, ?)
-- state.undefinedOfAMissingRow
delete from `reviews` where `reviews`.`order_id` = ?
select `id` from `orders`
-- OrderRepository.findOne
select `id` from `orders` where `orders`.`id` = ? order by `orders`.`id` desc limit ?
-- OrderRepository.newestOf
select `id` from `orders` order by `orders`.`id` desc
select `id` from `orders` where `orders`.`status` = ? order by `orders`.`id` desc
-- OrderRepository.search
select `orders`.`id` from `orders` left join `customers` on `customers`.`id` = `orders`.`buyer_id`
select `orders`.`id` from `orders` left join `customers` on `customers`.`id` = `orders`.`buyer_id` where (`customers`.`full_name` = ? and `orders`.`status` = ?)
select `orders`.`id` from `orders` left join `customers` on `customers`.`id` = `orders`.`buyer_id` where `customers`.`full_name` = ?
select `orders`.`id` from `orders` left join `customers` on `customers`.`id` = `orders`.`buyer_id` where `orders`.`status` = ?
-- only.indexHint
select `id` from `orders` USE INDEX (orders_buyer)
-- only.insertIgnore
insert ignore into `order_tags` (`order_id`, `tag_id`) values (?, ?)
-- only.insertOrUpdate
insert into `customers` (`id`, `full_name`, `email`, `active`, `referred_by_id`, `created_at`) values (default, ?, ?, default, default, default) on duplicate key update `full_name` = ?
-- only.insertOrUpdateWithValues
insert into `reviews` (`id`, `order_id`, `stars`, `hidden`, `slug`, `updated_at`) values (default, ?, ?, default, ?, default) on duplicate key update `stars` = values(`reviews`.`stars`), `updated_at` = ?
-- only.insertReturningId
insert into `orders` (`id`, `buyer_id`, `status`, `total`, `note`, `placed_at`, `deleted_at`) values (default, ?, default, default, default, default, default)
-- only.locked
select `id` from `orders` where `orders`.`id` = ? for update
-- only.lockedShared
select `id` from `orders` for share nowait
-- only.prepared
select `id` from `orders` where `orders`.`id` = ?
-- only.removeSome
delete from `orders` where `orders`.`status` = ? order by `orders`.`id` limit ?
-- only.updateSome
update `orders` set `note` = ? order by `orders`.`id` desc limit ?
