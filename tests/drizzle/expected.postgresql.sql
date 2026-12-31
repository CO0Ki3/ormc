-- shapes.aggregates
select count(*), count("note"), count(distinct "buyer_id"), sum("total"), avg("total"), min("placed_at"), max("placed_at") from "orders"
-- shapes.all
select "id", "buyer_id", "status", "total", "note", "placed_at", "deleted_at" from "orders"
-- shapes.andInOr
select "id" from "orders" where (("orders"."status" = $1 and "orders"."deleted_at" is null) or "orders"."id" = $2)
-- shapes.byId
select "id", "buyer_id", "status", "total", "note", "placed_at", "deleted_at" from "orders" where "orders"."id" = $1 limit $2
-- shapes.columns
select "id", "full_name" from "customers"
-- shapes.columnsWithoutOne
select "id", "full_name", "active", "referred_by_id", "created_at" from "customers"
-- shapes.compareWithSubquery
select "id" from "orders" where "orders"."total" = ((select max("total") from "orders"))
-- shapes.comparisons
select "id" from "order_lines" where ("order_lines"."sku" <> $1 and "order_lines"."quantity" > $2 and "order_lines"."quantity" >= $3 and "order_lines"."unit_price" < $4 and "order_lines"."unit_price" <= $5)
-- shapes.countInColumns
select "id", (select count(*) from "orders" where "orders"."buyer_id" = "customers"."id") from "customers"
-- shapes.countedRows
select count(*) as count from "orders" where "orders"."status" = $1;
-- shapes.dates
select "id" from "orders" where "orders"."placed_at" >= $1
-- shapes.distinct
select distinct "sku" from "order_lines"
-- shapes.emptyAnd
select "id" from "orders"
-- shapes.existing
select "id" from "orders" where (exists (select 1 from "order_lines" where "order_lines"."order_id" = "orders"."id") and not exists (select "order_id", "tag_id" from "order_tags" where "order_tags"."order_id" = "orders"."id"))
-- shapes.firstPage
select "id" from "orders" limit $1
-- shapes.fromSubquery
select "customers"."full_name", "total" from "customers" inner join (select "buyer_id", sum("total") as "total" from "orders" group by "orders"."buyer_id") "spent" on "spent"."buyer_id" = "customers"."id" where "total" is not null
-- shapes.grouped
select "buyer_id", count(*) from "orders" group by "orders"."buyer_id" having count(*) > $1 order by count(*) desc
-- shapes.groupedByTwo
select "sku", "order_id", sum("quantity" * "unit_price") from "order_lines" group by "order_lines"."sku", "order_lines"."order_id" having sum("order_lines"."quantity" * "order_lines"."unit_price") > $1 order by sum("order_lines"."quantity" * "order_lines"."unit_price") desc
-- shapes.inSubquery
select "id" from "orders" where "orders"."buyer_id" in (select "id" from "customers" where "customers"."active" = $1)
-- shapes.innerJoin
select "orders"."id", "customers"."full_name" from "orders" inner join "customers" on "orders"."buyer_id" = "customers"."id" where "customers"."active" = $1
-- shapes.insertGenerated
insert into "reviews" ("id", "order_id", "stars", "hidden", "slug", "updated_at") values (default, $1, $2, default, $3, default)
-- shapes.insertMany
insert into "order_lines" ("id", "order_id", "sku", "quantity", "unit_price") values (default, $1, $2, $3, $4), (default, $5, $6, $7, $8)
-- shapes.insertOne
insert into "customers" ("id", "full_name", "email", "active", "referred_by_id", "created_at") values (default, $1, $2, default, default, default)
-- shapes.insertSelect
insert into "order_tags" ("order_id", "tag_id") select "id", 1 as "tag_id" from "orders"
-- shapes.joinWithTwoConditions
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."note", "orders"."placed_at", "orders"."deleted_at", "order_lines"."sku", "order_lines"."quantity" from "orders" left join "order_lines" on ("order_lines"."order_id" = "orders"."id" and "order_lines"."quantity" > $1)
-- shapes.leftJoinAllColumns
select "orders"."id", "orders"."buyer_id", "orders"."status", "orders"."total", "orders"."note", "orders"."placed_at", "orders"."deleted_at", "customers"."id", "customers"."full_name", "customers"."email", "customers"."active", "customers"."referred_by_id", "customers"."created_at" from "orders" left join "customers" on "orders"."buyer_id" = "customers"."id"
-- shapes.lists
select "id" from "orders" where ("orders"."status" in ($1, $2) and "orders"."id" not in ($3, $4))
-- shapes.manyToMany
select "orders"."id", "tags"."label" from "orders" inner join "order_tags" on "order_tags"."order_id" = "orders"."id" inner join "tags" on "order_tags"."tag_id" = "tags"."id" where "tags"."label" = $1
-- shapes.namesFromKeys
select "id", "label", "sortKey" from "tags" order by "tags"."sortKey"
-- shapes.namesInSnakeCase
select "id", "label", "sort_key" from "tags" order by "tags"."sort_key"
-- shapes.negations
select "id" from "orders" where (not "orders"."id" = $1 and not ("orders"."id" = $2 and "orders"."note" is null) and not "orders"."note" is null)
-- shapes.oneConditionInAndOr
select "id" from "orders" where "orders"."id" = $1
-- shapes.orInAnd
select "id" from "orders" where (("orders"."status" = $1 or "orders"."status" = $2) and "orders"."note" is not null)
-- shapes.otherSchema
select "id", "status" from "archive"."orders" where "archive"."orders"."status" = $1
-- shapes.page
select "id" from "orders" order by "orders"."id" desc limit $1 offset $2
-- shapes.plainSql
select "orders"."id", count(*) from "orders" where "orders"."id" = $1 group by 1
-- shapes.ranges
select "id" from "orders" where ("orders"."id" between $1 and $2 and "orders"."id" not between $3 and $4)
-- shapes.relationsAll
select "id", "full_name", "email", "active", "referred_by_id", "created_at" from "customers" "customers"
-- shapes.relationsColumns
select "id", "full_name" from "customers" "customers" where "customers"."active" = $1 order by "customers"."created_at" desc limit $2 offset $3
-- shapes.relationsFirst
select "id", "full_name", "email", "active", "referred_by_id", "created_at" from "customers" "customers" where "customers"."id" = $1 limit $2
-- shapes.relationsMany
select "orders"."id", "orders"."status", "orders_lines"."data" as "lines" from "orders" "orders" left join lateral (select coalesce(json_agg(json_build_array("orders_lines"."sku") order by "orders_lines"."id" asc), '[]'::json) as "data" from (select * from "order_lines" "orders_lines" where ("orders_lines"."order_id" = "orders"."id" and "orders_lines"."quantity" > $1) order by "orders_lines"."id" asc limit $2) "orders_lines") "orders_lines" on true where "orders"."id" = $3 limit $4
-- shapes.relationsNested
select "customers"."id", "customers_orders"."data" as "orders" from "customers" "customers" left join lateral (select coalesce(json_agg(json_build_array("customers_orders"."id", "customers_orders_tags"."data")), '[]'::json) as "data" from "orders" "customers_orders" left join lateral (select coalesce(json_agg(json_build_array("customers_orders_tags_tag"."data")), '[]'::json) as "data" from "order_tags" "customers_orders_tags" left join lateral (select json_build_array("customers_orders_tags_tag"."id", "customers_orders_tags_tag"."label", "customers_orders_tags_tag"."sortKey") as "data" from (select * from "tags" "customers_orders_tags_tag" where "customers_orders_tags_tag"."id" = "customers_orders_tags"."tag_id" limit $1) "customers_orders_tags_tag") "customers_orders_tags_tag" on true where "customers_orders_tags"."order_id" = "customers_orders"."id") "customers_orders_tags" on true where "customers_orders"."buyer_id" = "customers"."id") "customers_orders" on true
-- shapes.relationsOne
select "orders"."id", "orders_buyer"."data" as "buyer" from "orders" "orders" left join lateral (select json_build_array("orders_buyer"."full_name") as "data" from (select * from "customers" "orders_buyer" where "orders_buyer"."id" = "orders"."buyer_id" limit $1) "orders_buyer") "orders_buyer" on true
-- shapes.relationsWithoutColumns
select "id", "full_name", "active", "referred_by_id", upper("full_name") as "shout" from "customers" "customers"
-- shapes.remove
delete from "order_lines" where ("order_lines"."order_id" = $1 and "order_lines"."sku" = $2)
-- shapes.removeAll
delete from "order_tags"
-- shapes.rightJoin
select "orders"."id" from "orders" right join "customers" on "orders"."buyer_id" = "customers"."id"
-- shapes.selfJoin
select "customers"."full_name", "referrer"."full_name" from "customers" left join "customers" "referrer" on "customers"."referred_by_id" = "referrer"."id"
-- shapes.sorted
select "id" from "orders" order by "orders"."placed_at" desc, "orders"."id" asc, "orders"."status"
-- shapes.sqlInColumns
select upper("full_name"), case when "active" then $1 else 'b' end as "kind" from "customers" order by kind
-- shapes.sqlInWhere
select "id" from "customers" where (lower("customers"."email") = $1 and "customers"."active" = $2)
-- shapes.sqlParts
select "id" from "customers" where "full_name" <> 'x' and id in ($1, $2)
-- shapes.sqlWithOr
select "id" from "customers" where ("customers"."active" = $1 and "customers"."id" = 1 or "customers"."id" = 2)
-- shapes.texts
select "id" from "customers" where ("customers"."full_name" like $1 and "customers"."email" not like $2)
-- shapes.transaction
delete from "order_lines" where "order_lines"."order_id" = $1
delete from "orders" where "orders"."id" = $1
-- shapes.twoColumns
select "id" from "order_lines" where "order_lines"."quantity" = "order_lines"."unit_price"
-- shapes.unionAll
(select "id" from "orders") union all (select "id" from "tags")
-- shapes.unions
(select "id" from "orders" where "orders"."id" = $1) union (select "id" from "customers") order by id asc  limit $2
-- shapes.update
update "orders" set "status" = $1, "note" = $2 where "orders"."id" = $3
-- shapes.updateAll
update "customers" set "active" = $1
-- shapes.updateGenerated
update "reviews" set "hidden" = $1, "updated_at" = $2 where "reviews"."id" = $3
-- shapes.updateWithSql
update "order_lines" set "quantity" = "order_lines"."quantity" + 1, "unit_price" = $1 where "order_lines"."id" = $2
-- shapes.view
select "id", "buyer_id", "status", "total", "note", "placed_at", "deleted_at" from "live_orders" where "live_orders"."status" = $1
-- shapes.viewJoined
select "live_orders"."id", "buyers"."full_name", "spent" from "live_orders" inner join "buyers" on "buyers"."id" = "live_orders"."buyer_id"
-- shapes.viewWithNames
select "id", "full_name", "spent" from "buyers" where "spent" > $1 order by "buyers"."full_name"
-- shapes.withQuery
with "paid" as (select "id", "buyer_id", "status", "total", "note", "placed_at", "deleted_at" from "orders" where "orders"."status" = $1) select "id", "buyer_id" from "paid" where "paid"."id" > $2
-- search.after
select "id" from "orders" where "orders"."deleted_at" is null order by "orders"."id" desc limit $1
select "id" from "orders" where ("orders"."deleted_at" is null and "orders"."id" < $1) order by "orders"."id" desc limit $2
-- search.anyColumn
select "id" from "customers" limit $1
select "id" from "customers" where ("customers"."full_name" like $1 or "customers"."email" like $2) limit $3
-- search.anyOf
select "id" from "customers" where "customers"."active" = $1
select "id" from "customers" where ("customers"."active" = $1 and "customers"."email" = $2)
select "id" from "customers" where ("customers"."active" = $1 and "customers"."full_name" = $2)
select "id" from "customers" where ("customers"."active" = $1 and ("customers"."full_name" = $2 or "customers"."email" = $3))
-- search.byKind
select "id" from "orders"
select "id" from "orders" where "orders"."deleted_at" is null
select "id" from "orders" where "orders"."status" = $1
-- search.changedInPlace
select "id" from "orders"
select "id" from "orders" limit $1
select "id" from "orders" where "orders"."status" = $1
select "id" from "orders" where "orders"."status" = $1 limit $2
-- search.columnsIf
select "id" from "orders"
select "id", "note" from "orders"
-- search.dynamicJoin
select "id" from "orders"
select "id" from "orders" where "orders"."id" >= $1
select "orders"."id" from "orders" inner join "customers" on "orders"."buyer_id" = "customers"."id" where "customers"."full_name" = $1
select "orders"."id" from "orders" inner join "customers" on "orders"."buyer_id" = "customers"."id" where "orders"."id" >= $1
-- search.existsIf
select "id" from "orders"
select "id" from "orders" where exists (select "id" from "order_lines" where ("order_lines"."order_id" = "orders"."id" and "order_lines"."sku" = $1))
-- search.filtered
select "id" from "customers" where "customers"."active" = $1
select "id" from "customers" where ("customers"."email" = $1 and "customers"."active" = $2)
select "id" from "customers" where ("customers"."full_name" = $1 and "customers"."active" = $2)
select "id" from "customers" where ("customers"."full_name" = $1 and "customers"."email" = $2 and "customers"."active" = $3)
-- search.helpers
select "orders"."id" from "orders" inner join "customers" on "orders"."buyer_id" = "customers"."id"
select "orders"."id" from "orders" inner join "customers" on "orders"."buyer_id" = "customers"."id" where "customers"."full_name" like $1
select "orders"."id" from "orders" inner join "customers" on "orders"."buyer_id" = "customers"."id" where "orders"."deleted_at" is null
select "orders"."id" from "orders" inner join "customers" on "orders"."buyer_id" = "customers"."id" where "orders"."status" = $1
select "orders"."id" from "orders" inner join "customers" on "orders"."buyer_id" = "customers"."id" where ("customers"."full_name" like $1 and "orders"."deleted_at" is null)
select "orders"."id" from "orders" inner join "customers" on "orders"."buyer_id" = "customers"."id" where ("customers"."full_name" like $1 and "orders"."status" = $2 and "orders"."deleted_at" is null)
select "orders"."id" from "orders" inner join "customers" on "orders"."buyer_id" = "customers"."id" where ("customers"."full_name" like $1 and "orders"."status" = $2)
select "orders"."id" from "orders" inner join "customers" on "orders"."buyer_id" = "customers"."id" where ("orders"."status" = $1 and "orders"."deleted_at" is null)
-- search.insertAll
insert into "order_lines" ("id", "order_id", "sku", "quantity", "unit_price") values (default, $1, $2, $3, $4)
insert into "order_lines" ("id", "order_id", "sku", "quantity", "unit_price") values (default, $1, $2, $3, $4), (default, $5, $6, $7, $8)
-- search.insertOptional
insert into "orders" ("id", "buyer_id", "status", "total", "note", "placed_at", "deleted_at") values (default, $1, default, default, $2, default, default)
insert into "orders" ("id", "buyer_id", "status", "total", "note", "placed_at", "deleted_at") values (default, $1, default, default, default, default, default)
-- search.kindOfSize
select "id" from "orders" order by id asc limit $1
select "id" from "orders" order by id desc limit $1
-- search.list
select "id" from "orders" where "orders"."id" in ($1)
select "id" from "orders" where "orders"."id" in ($1, $2)
select "id" from "orders" where false
-- search.listIfAny
select "id" from "orders" where "orders"."id" in ($1)
select "id" from "orders" where "orders"."id" in ($1, $2)
-- search.loop
select "id" from "customers"
select "id" from "customers" where ("customers"."full_name" like $1 or "customers"."email" like $2)
select "id" from "customers" where (("customers"."full_name" like $1 or "customers"."email" like $2) or ("customers"."full_name" like $3 or "customers"."email" like $4))
-- search.oneOrMore
select "id" from "orders"
select "id" from "orders" where "orders"."id" > $1
select "id" from "orders" where "orders"."status" = $1
select "id" from "orders" where ("orders"."status" = $1 or "orders"."id" > $2)
-- search.pages
select "id" from "orders" order by "orders"."id" asc limit $1
select "id" from "orders" order by "orders"."id" asc limit $1 offset $2
select "id" from "orders" where "orders"."status" = $1 order by "orders"."id" asc limit $2
select "id" from "orders" where "orders"."status" = $1 order by "orders"."id" asc limit $2 offset $3
select count(*) from "orders"
select count(*) from "orders" where "orders"."status" = $1
-- search.pushed
select "orders"."id" from "orders" inner join "customers" on "orders"."buyer_id" = "customers"."id"
select "orders"."id" from "orders" inner join "customers" on "orders"."buyer_id" = "customers"."id" where "customers"."full_name" like $1
select "orders"."id" from "orders" inner join "customers" on "orders"."buyer_id" = "customers"."id" where "orders"."status" = $1
select "orders"."id" from "orders" inner join "customers" on "orders"."buyer_id" = "customers"."id" where ("customers"."full_name" like $1 and "orders"."status" = $2)
-- search.pushedAfterFirst
select "id" from "orders" where "orders"."deleted_at" is null order by "orders"."id" desc
select "id" from "orders" where ("orders"."deleted_at" is null and "orders"."id" >= $1) order by "orders"."id" desc
select "id" from "orders" where ("orders"."deleted_at" is null and "orders"."status" = $1 and "orders"."id" >= $2) order by "orders"."id" desc
select "id" from "orders" where ("orders"."deleted_at" is null and "orders"."status" = $1) order by "orders"."id" desc
-- search.pushedOrNothing
select "id" from "customers"
select "id" from "customers" where "customers"."email" = $1
select "id" from "customers" where "customers"."full_name" = $1
select "id" from "customers" where ("customers"."full_name" = $1 and "customers"."email" = $2)
-- search.range
select "id" from "orders"
select "id" from "orders" where "orders"."id" <= $1
select "id" from "orders" where "orders"."id" >= $1
select "id" from "orders" where ("orders"."id" >= $1 and "orders"."id" <= $2)
-- search.reassigned
select "id" from "customers" where "customers"."active" = $1
select "id" from "customers" where ("customers"."active" = $1 and "customers"."full_name" = $2)
select "id" from "customers" where ("customers"."active" = $1 or "customers"."email" = $2)
select "id" from "customers" where (("customers"."active" = $1 and "customers"."full_name" = $2) or "customers"."email" = $3)
-- search.relationsIf
select "id" from "orders" "orders"
select "id" from "orders" "orders" where "orders"."status" = $1
select "orders"."id", "orders_lines"."data" as "lines" from "orders" "orders" left join lateral (select coalesce(json_agg(json_build_array("orders_lines"."sku")), '[]'::json) as "data" from "order_lines" "orders_lines" where "orders_lines"."order_id" = "orders"."id") "orders_lines" on true
select "orders"."id", "orders_lines"."data" as "lines" from "orders" "orders" left join lateral (select coalesce(json_agg(json_build_array("orders_lines"."sku")), '[]'::json) as "data" from "order_lines" "orders_lines" where "orders_lines"."order_id" = "orders"."id") "orders_lines" on true where "orders"."status" = $1
-- search.relationsWhere
select "id" from "orders" "orders"
select "id" from "orders" "orders" where "orders"."id" >= $1
select "id" from "orders" "orders" where "orders"."status" = $1
select "id" from "orders" "orders" where ("orders"."status" = $1 and "orders"."id" >= $2)
-- search.removeEach
delete from "orders" where "orders"."id" = $1
-- search.removeIf
delete from "orders" where "orders"."id" = $1
update "orders" set "deleted_at" = $1 where "orders"."id" = $2
-- search.shortCircuit
select "orders"."id" from "orders" inner join "customers" on "orders"."buyer_id" = "customers"."id" where "orders"."deleted_at" is null
select "orders"."id" from "orders" inner join "customers" on "orders"."buyer_id" = "customers"."id" where ("orders"."deleted_at" is null and "customers"."active" = $1)
select "orders"."id" from "orders" inner join "customers" on "orders"."buyer_id" = "customers"."id" where ("orders"."deleted_at" is null and "orders"."status" = $1 and "customers"."active" = $2)
select "orders"."id" from "orders" inner join "customers" on "orders"."buyer_id" = "customers"."id" where ("orders"."deleted_at" is null and "orders"."status" = $1)
-- search.sortedBy
select "id" from "customers" order by "customers"."created_at" asc
select "id" from "customers" order by "customers"."created_at" desc
select "id" from "customers" order by "customers"."full_name" asc
select "id" from "customers" order by "customers"."full_name" desc
-- search.sortedByMany
select "id" from "customers"
select "id" from "customers" order by "customers"."full_name" asc, "customers"."id" desc
select "id" from "customers" order by "customers"."id" desc
-- search.sortedByMap
select "id" from "customers" order by "customers"."created_at" asc, "customers"."id" asc
select "id" from "customers" order by "customers"."created_at" desc, "customers"."id" asc
select "id" from "customers" order by "customers"."full_name" asc, "customers"."id" asc
select "id" from "customers" order by "customers"."full_name" desc, "customers"."id" asc
-- search.sqlJoined
select 1 from "customers"
select 1 from "customers" where "customers"."email" = $1
select 1 from "customers" where "customers"."full_name" = $1
select 1 from "customers" where "customers"."full_name" = $1 and "customers"."email" = $2
-- search.sqlList
select "id" from "orders" where "orders"."id" in ($1)
select "id" from "orders" where "orders"."id" in ($1, $2)
select "id" from "orders" where "orders"."id" in ()
-- search.sqlPiece
select count(*) from "orders"
select count(*) from "orders" where "orders"."status" = $1
-- search.steps
update "orders" set "note" = $1 where "orders"."id" = $2
update "orders" set "status" = $1 where "orders"."id" = $2
-- search.ternaries
select "orders"."id" from "orders" inner join "customers" on "orders"."buyer_id" = "customers"."id"
select "orders"."id" from "orders" inner join "customers" on "orders"."buyer_id" = "customers"."id" where "customers"."full_name" like $1
select "orders"."id" from "orders" inner join "customers" on "orders"."buyer_id" = "customers"."id" where "orders"."status" = $1
select "orders"."id" from "orders" inner join "customers" on "orders"."buyer_id" = "customers"."id" where ("customers"."full_name" like $1 and "orders"."status" = $2)
-- search.updateChanges
update "reviews" set "hidden" = $1, "updated_at" = $2 where "reviews"."id" = $3
update "reviews" set "stars" = $1, "hidden" = $2, "updated_at" = $3 where "reviews"."id" = $4
update "reviews" set "stars" = $1, "updated_at" = $2 where "reviews"."id" = $3
-- search.updateGiven
update "customers" set "email" = $1 where "customers"."id" = $2
update "customers" set "full_name" = $1 where "customers"."id" = $2
update "customers" set "full_name" = $1, "email" = $2 where "customers"."id" = $3
-- search.updateSpread
update "customers" set "email" = $1 where "customers"."id" = $2
update "customers" set "email" = $1, "active" = $2 where "customers"."id" = $3
update "customers" set "full_name" = $1, "email" = $2 where "customers"."id" = $3
update "customers" set "full_name" = $1, "email" = $2, "active" = $3 where "customers"."id" = $4
-- search.wholeWhere
select "id" from "orders"
select "id" from "orders" where "orders"."status" = $1
-- search.words
select "id" from "customers" where "customers"."active" = $1
select "id" from "customers" where ("customers"."active" = $1 and "customers"."full_name" like $2 and "customers"."full_name" like $3)
select "id" from "customers" where ("customers"."active" = $1 and "customers"."full_name" like $2)
-- state.appended
select "customers"."id" from "customers" where true
select "customers"."id" from "customers" where true and "customers"."active"
select "customers"."id" from "customers" where true and "customers"."active" and "customers"."full_name" = $1
select "customers"."id" from "customers" where true and "customers"."full_name" = $1
-- state.appendedLater
select count(*) from "customers"
select count(*) from "customers" where "customers"."full_name" = $1
-- state.caught
delete from "orders" where "orders"."id" = $1
update "orders" set "note" = $1 where "orders"."id" = $2
-- state.filtersByName
select "id" from "orders" where "orders"."deleted_at" is null
select "id" from "orders" where ("orders"."deleted_at" is null and "orders"."id" <= $1 and "orders"."id" in (select "order_id" from "reviews" where "reviews"."stars" = $2))
select "id" from "orders" where ("orders"."deleted_at" is null and "orders"."id" <= $1)
select "id" from "orders" where ("orders"."deleted_at" is null and "orders"."id" >= $1 and "orders"."id" <= $2 and "orders"."id" in (select "order_id" from "reviews" where "reviews"."stars" = $3))
select "id" from "orders" where ("orders"."deleted_at" is null and "orders"."id" >= $1 and "orders"."id" <= $2)
select "id" from "orders" where ("orders"."deleted_at" is null and "orders"."id" >= $1 and "orders"."id" in (select "order_id" from "reviews" where "reviews"."stars" = $2))
select "id" from "orders" where ("orders"."deleted_at" is null and "orders"."id" >= $1)
select "id" from "orders" where ("orders"."deleted_at" is null and "orders"."id" in (select "order_id" from "reviews" where "reviews"."stars" = $1))
-- state.firstRound
delete from "orders" where "orders"."note" is null
update "orders" set "note" = $1 where "orders"."id" = $2
-- state.lastBefore
update "orders" set "buyer_id" = $1 where "orders"."id" = $2
-- state.memberOfState
delete from "orders" where "orders"."id" = $1
-- state.methodByName
select "id" from "orders" "orders" where "orders"."id" = $1
select "id" from "orders" "orders" where "orders"."id" = $1 limit $2
-- state.offsets
select "id" from "orders" order by "orders"."id" limit $1
select "id" from "orders" order by "orders"."id" limit $1 offset $2
-- state.pagesByCursor
select "id" from "orders" where "orders"."deleted_at" is null order by "orders"."id" limit $1
select "id" from "orders" where ("orders"."deleted_at" is null and "orders"."id" > $1) order by "orders"."id" limit $2
-- state.pagesFromNull
select "id" from "orders" limit $1
select "id" from "orders" where "orders"."id" > $1 limit $2
-- state.questionsAboutOneList
delete from "orders" where "orders"."id" = $1
select "id" from "orders" order by "orders"."id" desc
-- state.rejected
delete from "customers" where "customers"."id" = $1
delete from "orders" where "orders"."id" = $1
update "orders" set "note" = $1 where "orders"."id" = $2
-- state.stateOfCallback
delete from "orders" where "orders"."id" = $1
delete from "orders" where "orders"."note" is null
-- state.transactionInTransaction
delete from "orders" where "orders"."id" = $1
delete from "reviews" where "reviews"."order_id" = $1
-- state.undefinedForAnOperator
select "id" from "customers" where "customers"."full_name" = $1
select "id" from "customers" where "customers"."full_name" between $1 and $2
select "id" from "customers" where "customers"."full_name" in ($1, $2)
select "id" from "customers" where ("customers"."full_name" <> $1 and "customers"."id" = $2)
-- state.undefinedOfAMissingRow
delete from "reviews" where "reviews"."order_id" = $1
select "id" from "orders"
-- OrderRepository.findOne
select "id" from "orders" where "orders"."id" = $1 order by "orders"."id" desc limit $2
-- OrderRepository.newestOf
select "id" from "orders" order by "orders"."id" desc
select "id" from "orders" where "orders"."status" = $1 order by "orders"."id" desc
-- OrderRepository.search
select "orders"."id" from "orders" left join "customers" on "customers"."id" = "orders"."buyer_id"
select "orders"."id" from "orders" left join "customers" on "customers"."id" = "orders"."buyer_id" where "customers"."full_name" = $1
select "orders"."id" from "orders" left join "customers" on "customers"."id" = "orders"."buyer_id" where "orders"."status" = $1
select "orders"."id" from "orders" left join "customers" on "customers"."id" = "orders"."buyer_id" where ("customers"."full_name" = $1 and "orders"."status" = $2)
-- only.anyCase
select "id" from "customers"
select "id" from "customers" where "customers"."full_name" ilike $1
-- only.anyInList
select "id" from "orders" where "orders"."id" = any(($1))
select "id" from "orders" where "orders"."id" = any(($1, $2))
select "id" from "orders" where "orders"."id" = any(())
-- only.casts
select count(*)::int, count(*) filter (where "status" = 'paid')::int from "orders"
-- only.distinctOn
select distinct on ("orders"."buyer_id") "id", "buyer_id", "status", "total", "note", "placed_at", "deleted_at" from "orders" order by "orders"."buyer_id", "orders"."placed_at" desc
-- only.fullJoin
select "orders"."id" from "orders" full join "customers" on "orders"."buyer_id" = "customers"."id"
-- only.insertOrNothing
insert into "order_tags" ("order_id", "tag_id") values ($1, $2) on conflict do nothing
-- only.insertOrNothingFor
insert into "customers" ("id", "full_name", "email", "active", "referred_by_id", "created_at") values (default, $1, $2, default, default, default) on conflict ("email") do nothing
-- only.insertOrUpdate
insert into "customers" ("id", "full_name", "email", "active", "referred_by_id", "created_at") values (default, $1, $2, default, default, default) on conflict ("email") do update set "full_name" = $3, "active" = excluded.active
-- only.insertOrUpdateIf
insert into "order_tags" ("order_id", "tag_id") values ($1, $2) on conflict ("order_id","tag_id") do update set "tag_id" = $3 where "order_tags"."tag_id" > $4 returning "order_id", "tag_id"
-- only.insertReturning
insert into "customers" ("id", "full_name", "email", "active", "referred_by_id", "created_at") values (default, $1, $2, default, default, default) returning "id", "full_name", "email", "active", "referred_by_id", "created_at"
-- only.insertReturningId
insert into "orders" ("id", "buyer_id", "status", "total", "note", "placed_at", "deleted_at") values (default, $1, default, default, default, default, default) returning "id"
-- only.intersected
(select "id" from "orders") intersect (select "id" from "customers")
-- only.lateral
select "customers"."id", "last"."id" from "customers" left join lateral (select "id", "buyer_id", "status", "total", "note", "placed_at", "deleted_at" from "orders" where "orders"."buyer_id" = "customers"."id" order by "orders"."id" desc limit $1) "last" on true
-- only.locked
select "id" from "orders" where "orders"."id" = $1 for update
-- only.lockedNext
select "id" from "orders" where "orders"."status" = $1 limit $2 for update skip locked
-- only.lockedOf
select "orders"."id" from "orders" inner join "customers" on "orders"."buyer_id" = "customers"."id" where "orders"."id" = $1 for update of "orders" nowait
-- only.nullsLast
select "id" from "orders" order by "orders"."note" desc nulls last
-- only.prepared
select "id" from "orders" where "orders"."id" = $1
-- only.removeReturning
delete from "reviews" where "reviews"."id" = $1 returning "id"
-- only.updateFrom
update "orders" set "note" = "customers"."full_name" from "customers" where ("orders"."buyer_id" = "customers"."id" and "customers"."active" = $1)
-- only.updateReturning
update "customers" set "active" = $1 where "customers"."id" = $2 returning "id", "full_name", "email", "active", "referred_by_id", "created_at"
update "customers" set "full_name" = $1, "active" = $2 where "customers"."id" = $3 returning "id", "full_name", "email", "active", "referred_by_id", "created_at"
-- only.withChanges
with "removed" as (delete from "order_lines" where "order_lines"."quantity" = $1 returning "order_id") update "orders" set "note" = $2 where "orders"."id" in (select "order_id" from "removed")
