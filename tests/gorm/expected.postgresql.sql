-- Shapes.AssociationCount
SELECT count(*) FROM "order_lines" WHERE quantity > $1 AND "order_lines"."order_id" = $2
-- Shapes.AssociationFind
SELECT "tags"."code","tags"."label" FROM "tags" JOIN "order_tags" ON "order_tags"."tag_code" = "tags"."code" AND "order_tags"."order_id" = $1
-- Shapes.Count
SELECT count(*) FROM "orders" WHERE status = $1 AND "orders"."deleted_at" IS NULL
-- Shapes.CountColumn
SELECT COUNT("customer_id") FROM "orders" WHERE "orders"."deleted_at" IS NULL
-- Shapes.CountDistinct
SELECT COUNT(DISTINCT("customer_id")) FROM "orders" WHERE "orders"."deleted_at" IS NULL
-- Shapes.CountGroups
SELECT count(*) FROM "orders" WHERE "orders"."deleted_at" IS NULL GROUP BY "status"
-- Shapes.CountOfPreload
SELECT count(*) FROM "orders" WHERE "orders"."deleted_at" IS NULL LIMIT $1
-- Shapes.CountThenFind
SELECT * FROM "orders" WHERE status = $1 AND "orders"."deleted_at" IS NULL ORDER BY id LIMIT $2
SELECT count(*) FROM "orders" WHERE status = $1 AND "orders"."deleted_at" IS NULL
-- Shapes.Distinct
SELECT DISTINCT "status","total" FROM "orders" WHERE "orders"."deleted_at" IS NULL ORDER BY status
-- Shapes.Exists
SELECT count(*) > 0 FROM "orders" WHERE total > $1 AND "orders"."deleted_at" IS NULL
-- Shapes.Find
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL
-- Shapes.FindByKeys
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL
SELECT * FROM "orders" WHERE "orders"."id" = $1 AND "orders"."deleted_at" IS NULL
SELECT * FROM "orders" WHERE "orders"."id" IN ($1,$2) AND "orders"."deleted_at" IS NULL
-- Shapes.FindInline
SELECT * FROM "orders" WHERE (status = $1 AND total > $2) AND "orders"."deleted_at" IS NULL
-- Shapes.FindInlineStruct
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL
SELECT * FROM "orders" WHERE "orders"."status" = $1 AND "orders"."deleted_at" IS NULL
-- Shapes.FindMaps
SELECT * FROM "orders"
-- Shapes.FindOne
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL LIMIT $1
-- Shapes.FindOtherTable
SELECT * FROM "product_reviews"
-- Shapes.FindPart
SELECT "orders"."id","orders"."total" FROM "orders" WHERE "orders"."deleted_at" IS NULL
-- Shapes.First
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL ORDER BY "orders"."id" LIMIT $1
-- Shapes.FirstByID
SELECT * FROM "orders" WHERE "orders"."id" = $1 AND "orders"."deleted_at" IS NULL ORDER BY "orders"."id" LIMIT $2
-- Shapes.FirstByText
SELECT * FROM "orders" WHERE id = $1 AND "orders"."deleted_at" IS NULL ORDER BY "orders"."id" LIMIT $2
-- Shapes.FirstByTextKey
SELECT * FROM "tags" WHERE code = $1 ORDER BY "tags"."code" LIMIT $2
-- Shapes.FirstOfFilled
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL AND "orders"."id" = $1 ORDER BY "orders"."id" LIMIT $2
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL ORDER BY "orders"."id" LIMIT $1
-- Shapes.FirstOrdered
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL ORDER BY total DESC,"orders"."id" LIMIT $1
-- Shapes.FirstWithoutKey
SELECT "orders"."id","orders"."total" FROM "orders" WHERE "orders"."deleted_at" IS NULL ORDER BY "orders"."id" LIMIT $1
-- Shapes.ForUpdate
SELECT * FROM "orders" WHERE "orders"."id" = $1 AND "orders"."deleted_at" IS NULL ORDER BY "orders"."id" LIMIT $2 FOR UPDATE
-- Shapes.ForUpdateSkipLocked
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL LIMIT $1 FOR UPDATE SKIP LOCKED
-- Shapes.GenericFind
SELECT * FROM "orders" WHERE status = $1 AND "orders"."deleted_at" IS NULL ORDER BY id
-- Shapes.GenericFirst
SELECT * FROM "orders" WHERE id = $1 AND "orders"."deleted_at" IS NULL ORDER BY "orders"."id" LIMIT $2
-- Shapes.GenericHelper
SELECT * FROM "customers" WHERE id = $1 AND "customers"."deleted_at" IS NULL ORDER BY "customers"."id" LIMIT $2
-- Shapes.GenericReuse
SELECT * FROM "orders" WHERE total > $1 AND status = $2 AND "orders"."deleted_at" IS NULL
-- Shapes.GroupBy
SELECT status, count(*) as count FROM "orders" WHERE "orders"."deleted_at" IS NULL GROUP BY "status" HAVING count(*) > $1 ORDER BY count DESC
-- Shapes.InBatches
SELECT * FROM "orders" WHERE total > $1 AND "orders"."deleted_at" IS NULL ORDER BY "orders"."id" LIMIT $2
SELECT * FROM "orders" WHERE total > $1 AND "orders"."id" > $2 AND "orders"."deleted_at" IS NULL ORDER BY "orders"."id" LIMIT $3
-- Shapes.JoinAssociation
SELECT "orders"."id","orders"."created_at","orders"."updated_at","orders"."deleted_at","orders"."customer_id","orders"."status","orders"."total","orders"."placed_at","orders"."remark","Customer"."id" AS "Customer__id","Customer"."created_at" AS "Customer__created_at","Customer"."updated_at" AS "Customer__updated_at","Customer"."deleted_at" AS "Customer__deleted_at","Customer"."name" AS "Customer__name","Customer"."email" AS "Customer__email","Customer"."phone" AS "Customer__phone","Customer"."active" AS "Customer__active","Customer"."address_city" AS "Customer__address_city","Customer"."address_zip_code" AS "Customer__address_zip_code" FROM "orders" LEFT JOIN "customers" "Customer" ON "orders"."customer_id" = "Customer"."id" AND "Customer"."deleted_at" IS NULL WHERE "orders"."deleted_at" IS NULL
-- Shapes.JoinAssociationCondition
SELECT "orders"."id","orders"."created_at","orders"."updated_at","orders"."deleted_at","orders"."customer_id","orders"."status","orders"."total","orders"."placed_at","orders"."remark","Customer"."id" AS "Customer__id","Customer"."created_at" AS "Customer__created_at","Customer"."updated_at" AS "Customer__updated_at","Customer"."deleted_at" AS "Customer__deleted_at","Customer"."name" AS "Customer__name","Customer"."email" AS "Customer__email","Customer"."phone" AS "Customer__phone","Customer"."active" AS "Customer__active","Customer"."address_city" AS "Customer__address_city","Customer"."address_zip_code" AS "Customer__address_zip_code" FROM "orders" LEFT JOIN "customers" "Customer" ON "orders"."customer_id" = "Customer"."id" AND ("Customer"."deleted_at" IS NULL AND "Customer"."active" = $1) WHERE Customer.name = $2 AND "orders"."deleted_at" IS NULL
-- Shapes.JoinFirst
SELECT "orders"."id","orders"."created_at","orders"."updated_at","orders"."deleted_at","orders"."customer_id","orders"."status","orders"."total","orders"."placed_at","orders"."remark" FROM "orders" JOIN customers ON customers.id = orders.customer_id WHERE "orders"."deleted_at" IS NULL ORDER BY "orders"."id" LIMIT $1
-- Shapes.JoinInner
SELECT "customers"."id","customers"."created_at","customers"."updated_at","customers"."deleted_at","customers"."name","customers"."email","customers"."phone","customers"."active","customers"."address_city","customers"."address_zip_code","Profile"."customer_id" AS "Profile__customer_id","Profile"."motto" AS "Profile__motto" FROM "customers" INNER JOIN "profiles" "Profile" ON "customers"."id" = "Profile"."customer_id" WHERE "customers"."deleted_at" IS NULL
-- Shapes.JoinSelect
SELECT o.id, o.total FROM orders o JOIN customers c ON c.id = o.customer_id WHERE c.active = $1 ORDER BY o.id desc
-- Shapes.JoinText
SELECT "orders"."id","orders"."created_at","orders"."updated_at","orders"."deleted_at","orders"."customer_id","orders"."status","orders"."total","orders"."placed_at","orders"."remark" FROM "orders" LEFT JOIN customers c ON c.id = orders.customer_id AND c.active = $1 WHERE c.email = $2 AND "orders"."deleted_at" IS NULL
-- Shapes.Last
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL ORDER BY "orders"."id" DESC LIMIT $1
-- Shapes.LimitCancelled
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL 
-- Shapes.LimitOffset
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL LIMIT $1 OFFSET $2
-- Shapes.OffsetOnly
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL OFFSET $1
-- Shapes.Omit
SELECT "orders"."id","orders"."created_at","orders"."updated_at","orders"."deleted_at","orders"."customer_id","orders"."status","orders"."placed_at" FROM "orders" WHERE "orders"."deleted_at" IS NULL
-- Shapes.OrderByColumn
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL ORDER BY "total" DESC,id
-- Shapes.Pluck
SELECT "email" FROM "customers" WHERE active = $1 AND "customers"."deleted_at" IS NULL
-- Shapes.PluckDistinct
SELECT DISTINCT "status" FROM "orders" WHERE "orders"."deleted_at" IS NULL
-- Shapes.Preload
SELECT * FROM "customers" WHERE "customers"."deleted_at" IS NULL
SELECT * FROM "orders" WHERE "orders"."customer_id" = $1 AND "orders"."deleted_at" IS NULL
-- Shapes.PreloadAll
SELECT * FROM "customers" WHERE "customers"."id" = $1 AND "customers"."deleted_at" IS NULL
SELECT * FROM "order_lines" WHERE "order_lines"."order_id" = $1
SELECT * FROM "order_tags" WHERE "order_tags"."order_id" = $1
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL
SELECT * FROM "tags" WHERE "tags"."code" = $1
-- Shapes.PreloadCondition
SELECT * FROM "customers" WHERE "customers"."deleted_at" IS NULL
SELECT * FROM "orders" WHERE "orders"."customer_id" = $1 AND status = $2 AND "orders"."deleted_at" IS NULL
-- Shapes.PreloadFunction
SELECT "id","customer_id" FROM "orders" WHERE "orders"."customer_id" = $1 AND "orders"."deleted_at" IS NULL ORDER BY orders.total DESC
SELECT * FROM "customers" WHERE "customers"."deleted_at" IS NULL
-- Shapes.PreloadManyToMany
SELECT * FROM "customers" WHERE "customers"."id" = $1 AND "customers"."deleted_at" IS NULL
SELECT * FROM "order_tags" WHERE "order_tags"."order_id" = $1
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL ORDER BY "orders"."id" LIMIT $1
SELECT * FROM "tags" WHERE "tags"."code" = $1
-- Shapes.PreloadNested
SELECT * FROM "customers" WHERE "customers"."deleted_at" IS NULL
SELECT * FROM "order_lines" WHERE "order_lines"."order_id" = $1
SELECT * FROM "orders" WHERE "orders"."customer_id" = $1 AND "orders"."deleted_at" IS NULL
SELECT * FROM "profiles" WHERE "profiles"."customer_id" = $1
-- Shapes.Raw
SELECT id, total FROM orders WHERE status = $1 AND id IN ($2,$3)
-- Shapes.RawNamed
SELECT id, total FROM orders WHERE total > $1 AND total < $2
-- Shapes.ReuseContext
SELECT * FROM "orders" WHERE total > $1 AND status = $2 AND "orders"."deleted_at" IS NULL
-- Shapes.ReuseFilled
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL ORDER BY "orders"."id" LIMIT $1
SELECT * FROM "orders" WHERE status = $1 AND "orders"."deleted_at" IS NULL AND "orders"."id" = $2 ORDER BY "orders"."id" LIMIT $3
SELECT * FROM "orders" WHERE status = $1 AND "orders"."deleted_at" IS NULL ORDER BY "orders"."id" LIMIT $2
-- Shapes.ReuseLeaks
SELECT * FROM "orders" WHERE total > $1 AND status = $2 AND "orders"."deleted_at" IS NULL
SELECT * FROM "orders" WHERE total > $1 AND status = $2 AND "orders"."deleted_at" IS NULL AND status = $3
-- Shapes.ReuseSession
SELECT * FROM "orders" WHERE total > $1 AND status = $2 AND "orders"."deleted_at" IS NULL
-- Shapes.Row
SELECT sum(total) FROM "orders"
-- Shapes.Rows
SELECT * FROM "orders" WHERE status = $1 AND "orders"."deleted_at" IS NULL
-- Shapes.SelectArguments
SELECT id, COALESCE(total, $1) AS total FROM "orders" WHERE "orders"."deleted_at" IS NULL
-- Shapes.SelectList
SELECT "id","status" FROM "orders" WHERE "orders"."deleted_at" IS NULL
-- Shapes.SelectNames
SELECT "id","status","remark" FROM "orders" WHERE "orders"."deleted_at" IS NULL
-- Shapes.SelectText
SELECT id, total FROM "orders" WHERE "orders"."deleted_at" IS NULL
-- Shapes.SessionNew
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL
-- Shapes.Table
SELECT "id","total" FROM "orders" WHERE total > $1
-- Shapes.TableAlias
SELECT * FROM orders AS o WHERE o.total > $1 AND "o"."deleted_at" IS NULL
-- Shapes.TableSubquery
SELECT count(*) FROM (SELECT "customer_id" FROM "orders" WHERE "orders"."deleted_at" IS NULL GROUP BY "customer_id") AS t
-- Shapes.Take
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL LIMIT $1
-- Shapes.Unscoped
SELECT * FROM "orders" WHERE deleted_at IS NOT NULL
-- Shapes.WhereAndOr
SELECT * FROM "orders" WHERE (status = $1 AND total > 1 OR ("orders"."customer_id" = $2 AND "orders"."status" = $3)) AND "orders"."deleted_at" IS NULL
-- Shapes.WhereClause
SELECT * FROM "orders" WHERE "status" = $1 AND "id" IN ($2,$3) AND "orders"."deleted_at" IS NULL
-- Shapes.WhereColumnOnly
SELECT * FROM "orders" WHERE "status" = $1 AND "customer_id" IN ($2,$3) AND "orders"."deleted_at" IS NULL
-- Shapes.WhereGroup
SELECT * FROM "orders" WHERE (status = $1 OR status = $2) AND total > $3 AND "orders"."deleted_at" IS NULL
-- Shapes.WhereMap
SELECT * FROM "orders" WHERE ("orders"."customer_id" IN ($1,$2) AND "orders"."placed_at" IS NULL AND "orders"."status" = $3) AND "orders"."deleted_at" IS NULL
-- Shapes.WhereNamed
SELECT * FROM "customers" WHERE (name = $1 OR email = $2) AND "customers"."deleted_at" IS NULL
-- Shapes.WhereNot
SELECT * FROM "orders" WHERE NOT status = $1 AND "orders"."total" NOT IN ($2,$3) AND "orders"."deleted_at" IS NULL
-- Shapes.WhereNull
SELECT * FROM "orders" WHERE placed_at IS NULL AND remark = $1 AND "orders"."deleted_at" IS NULL
-- Shapes.WhereNumber
SELECT * FROM "orders" WHERE "orders"."id" = $1 AND "orders"."deleted_at" IS NULL
-- Shapes.WhereOr
SELECT * FROM "orders" WHERE (status = $1 OR status = $2) AND "orders"."deleted_at" IS NULL
-- Shapes.WhereOrInText
SELECT * FROM "orders" WHERE (status = $1 OR total > $2) AND customer_id = $3 AND "orders"."deleted_at" IS NULL
-- Shapes.WhereStructFields
SELECT * FROM "orders" WHERE ("orders"."status" = $1 AND "orders"."total" = $2) AND "orders"."deleted_at" IS NULL
-- Shapes.WhereSubquery
SELECT * FROM "orders" WHERE customer_id IN (SELECT "id" FROM "customers" WHERE active = $1 AND "customers"."deleted_at" IS NULL) AND "orders"."deleted_at" IS NULL
-- Shapes.WhereTuples
SELECT * FROM "order_lines" WHERE (order_id, sku) IN (($1,$2),($3,$4))
-- Shapes.WhereTwice
SELECT * FROM "orders" WHERE status = $1 AND total > $2 AND "orders"."deleted_at" IS NULL
-- Search.AnyLimit
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL 
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL LIMIT $1
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL LIMIT $1 OFFSET $2
-- Search.ByHelpers
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL ORDER BY orders.id
SELECT * FROM "orders" WHERE (orders.remark LIKE $1 OR orders.status LIKE $2) AND "orders"."deleted_at" IS NULL ORDER BY orders.id
SELECT * FROM "orders" WHERE orders.status = $1 AND "orders"."deleted_at" IS NULL ORDER BY orders.id
SELECT * FROM "orders" WHERE orders.status = $1 AND (orders.remark LIKE $2 OR orders.status LIKE $3) AND "orders"."deleted_at" IS NULL ORDER BY orders.id
-- Search.ByIDs
SELECT * FROM "orders" WHERE id IN ($1) AND "orders"."deleted_at" IS NULL
SELECT * FROM "orders" WHERE id IN ($1,$2) AND "orders"."deleted_at" IS NULL
SELECT * FROM "orders" WHERE id IN (NULL) AND "orders"."deleted_at" IS NULL
-- Search.ByIDsIfAny
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL
SELECT * FROM "orders" WHERE id IN ($1) AND "orders"."deleted_at" IS NULL
SELECT * FROM "orders" WHERE id IN ($1,$2) AND "orders"."deleted_at" IS NULL
-- Search.ByMap
SELECT * FROM "orders" WHERE "orders"."customer_id" = $1 AND "orders"."deleted_at" IS NULL
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL
SELECT * FROM "orders" WHERE "orders"."status" = $1 AND "orders"."deleted_at" IS NULL
SELECT * FROM "orders" WHERE ("orders"."customer_id" = $1 AND "orders"."status" = $2) AND "orders"."deleted_at" IS NULL
-- Search.ByName
SELECT * FROM "customers" WHERE "customers"."deleted_at" IS NULL
SELECT * FROM "customers" WHERE name = $1 AND "customers"."deleted_at" IS NULL
-- Search.ByStruct
SELECT * FROM "orders" WHERE "orders"."customer_id" = $1 AND "orders"."deleted_at" IS NULL
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL
SELECT * FROM "orders" WHERE "orders"."remark" = $1 AND "orders"."deleted_at" IS NULL
SELECT * FROM "orders" WHERE "orders"."status" = $1 AND "orders"."deleted_at" IS NULL
SELECT * FROM "orders" WHERE ("orders"."customer_id" = $1 AND "orders"."remark" = $2) AND "orders"."deleted_at" IS NULL
SELECT * FROM "orders" WHERE ("orders"."customer_id" = $1 AND "orders"."status" = $2 AND "orders"."remark" = $3) AND "orders"."deleted_at" IS NULL
SELECT * FROM "orders" WHERE ("orders"."customer_id" = $1 AND "orders"."status" = $2) AND "orders"."deleted_at" IS NULL
SELECT * FROM "orders" WHERE ("orders"."status" = $1 AND "orders"."remark" = $2) AND "orders"."deleted_at" IS NULL
-- Search.BySwitch
SELECT * FROM "orders" WHERE total > $1 AND status <> $2 AND "orders"."deleted_at" IS NULL
SELECT * FROM "orders" WHERE total > $1 AND status = $2 AND "orders"."deleted_at" IS NULL
-- Search.ByTwo
SELECT * FROM "customers" WHERE "customers"."deleted_at" IS NULL ORDER BY id DESC
SELECT * FROM "customers" WHERE email = $1 AND "customers"."deleted_at" IS NULL ORDER BY id DESC
SELECT * FROM "customers" WHERE name LIKE $1 AND "customers"."deleted_at" IS NULL ORDER BY id DESC
SELECT * FROM "customers" WHERE name LIKE $1 AND email = $2 AND "customers"."deleted_at" IS NULL ORDER BY id DESC
-- Search.DroppedResult
SELECT * FROM "customers" WHERE "customers"."deleted_at" IS NULL
SELECT * FROM "customers" WHERE active = $1 AND "customers"."deleted_at" IS NULL
SELECT * FROM "customers" WHERE active = $1 AND name = $2 AND "customers"."deleted_at" IS NULL
-- Search.GroupedOr
SELECT * FROM "orders" WHERE total > 0 AND (remark = $1 OR status = $2) AND "orders"."deleted_at" IS NULL
SELECT * FROM "orders" WHERE total > 0 AND remark = $1 AND "orders"."deleted_at" IS NULL
-- Search.InLoop
SELECT * FROM "orders" WHERE remark LIKE $1 AND remark LIKE $2 AND "orders"."deleted_at" IS NULL
-- Search.JoinIfNeeded
SELECT "orders"."id","orders"."created_at","orders"."updated_at","orders"."deleted_at","orders"."customer_id","orders"."status","orders"."total","orders"."placed_at","orders"."remark" FROM "orders" JOIN customers ON customers.id = orders.customer_id WHERE customers.email = $1 AND "orders"."deleted_at" IS NULL
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL
-- Search.Joined
SELECT * FROM "customers" WHERE (id > $1 AND active = $2) AND "customers"."deleted_at" IS NULL
SELECT * FROM "customers" WHERE (id > $1 AND name = $2 AND active = $3) AND "customers"."deleted_at" IS NULL
SELECT * FROM "customers" WHERE (id > $1 AND name = $2) AND "customers"."deleted_at" IS NULL
SELECT * FROM "customers" WHERE id > $1 AND "customers"."deleted_at" IS NULL
-- Search.LimitIfPositive
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL ORDER BY id
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL ORDER BY id LIMIT $1
-- Search.OrInLoop
SELECT * FROM "orders" WHERE (total > $1 OR id = $2 OR id = $3) AND "orders"."deleted_at" IS NULL
SELECT * FROM "orders" WHERE (total > $1 OR id = $2) AND "orders"."deleted_at" IS NULL
SELECT * FROM "orders" WHERE total > $1 AND "orders"."deleted_at" IS NULL
-- Search.Page
SELECT * FROM "order_lines" WHERE "order_lines"."order_id" = $1
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL 
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL LIMIT $1
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL LIMIT $1 OFFSET $2
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL OFFSET $1
SELECT * FROM "orders" WHERE customer_id = $1 AND "orders"."deleted_at" IS NULL 
SELECT * FROM "orders" WHERE customer_id = $1 AND "orders"."deleted_at" IS NULL LIMIT $2
SELECT * FROM "orders" WHERE customer_id = $1 AND "orders"."deleted_at" IS NULL LIMIT $2 OFFSET $3
SELECT * FROM "orders" WHERE customer_id = $1 AND "orders"."deleted_at" IS NULL OFFSET $2
SELECT * FROM "orders" WHERE status = $1 AND "orders"."deleted_at" IS NULL 
SELECT * FROM "orders" WHERE status = $1 AND "orders"."deleted_at" IS NULL LIMIT $2
SELECT * FROM "orders" WHERE status = $1 AND "orders"."deleted_at" IS NULL LIMIT $2 OFFSET $3
SELECT * FROM "orders" WHERE status = $1 AND "orders"."deleted_at" IS NULL OFFSET $2
SELECT * FROM "orders" WHERE status = $1 AND customer_id = $2 AND "orders"."deleted_at" IS NULL 
SELECT * FROM "orders" WHERE status = $1 AND customer_id = $2 AND "orders"."deleted_at" IS NULL LIMIT $3
SELECT * FROM "orders" WHERE status = $1 AND customer_id = $2 AND "orders"."deleted_at" IS NULL LIMIT $3 OFFSET $4
SELECT * FROM "orders" WHERE status = $1 AND customer_id = $2 AND "orders"."deleted_at" IS NULL OFFSET $3
SELECT count(*) FROM "orders" WHERE "orders"."deleted_at" IS NULL
SELECT count(*) FROM "orders" WHERE customer_id = $1 AND "orders"."deleted_at" IS NULL
SELECT count(*) FROM "orders" WHERE status = $1 AND "orders"."deleted_at" IS NULL
SELECT count(*) FROM "orders" WHERE status = $1 AND customer_id = $2 AND "orders"."deleted_at" IS NULL
-- Search.PreloadIf
SELECT * FROM "order_lines" WHERE "order_lines"."order_id" = $1
SELECT * FROM "orders" WHERE id = $1 AND "orders"."deleted_at" IS NULL ORDER BY "orders"."id" LIMIT $2
-- Search.RawIf
SELECT id, total FROM orders WHERE deleted_at IS NULL
SELECT id, total FROM orders WHERE deleted_at IS NULL AND status = $1
-- Search.Scoped
SELECT * FROM "orders" WHERE status = $1 AND total > $2 AND "orders"."deleted_at" IS NULL LIMIT $3
SELECT * FROM "orders" WHERE status = $1 AND total > $2 AND "orders"."deleted_at" IS NULL LIMIT $3 OFFSET $4
SELECT * FROM "orders" WHERE total > $1 AND "orders"."deleted_at" IS NULL LIMIT $2
SELECT * FROM "orders" WHERE total > $1 AND "orders"."deleted_at" IS NULL LIMIT $2 OFFSET $3
-- Search.Sorted
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL ORDER BY created_at
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL ORDER BY created_at DESC
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL ORDER BY total
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL ORDER BY total DESC
-- Search.SortedByFormat
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL ORDER BY total asc, id asc
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL ORDER BY total desc, id desc
-- Search.WithDeleted
SELECT * FROM "orders"
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL
-- Writes.AssociationAppend
INSERT INTO "order_tags" ("order_id","tag_code") VALUES ($1,$2) ON CONFLICT DO NOTHING
INSERT INTO "tags" ("code","label") VALUES ($1,$2) ON CONFLICT DO NOTHING
UPDATE "orders" SET "updated_at"=$1 WHERE "orders"."deleted_at" IS NULL AND "id" = $2
-- Writes.AssociationClear
DELETE FROM "order_tags" WHERE "order_tags"."order_id" = $1
-- Writes.AssociationDelete
UPDATE "order_lines" SET "order_id"=$1 WHERE "order_lines"."order_id" = $2 AND "order_lines"."id" = $3
-- Writes.AssociationReplace
DELETE FROM "order_tags" WHERE "order_tags"."order_id" = $1 AND "order_tags"."tag_code" NOT IN ($2,$3)
INSERT INTO "order_tags" ("order_id","tag_code") VALUES ($1,$2),($3,$4) ON CONFLICT DO NOTHING
INSERT INTO "tags" ("code","label") VALUES ($1,$2),($3,$4) ON CONFLICT DO NOTHING
UPDATE "orders" SET "updated_at"=$1 WHERE "orders"."deleted_at" IS NULL AND "id" = $2
-- Writes.BeginCommit
DELETE FROM order_lines WHERE order_id = $1
-- Writes.Create
INSERT INTO "customers" ("created_at","updated_at","deleted_at","name","email","phone","active","address_city","address_zip_code") VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9) RETURNING "id"
-- Writes.CreateInBatches
INSERT INTO "order_lines" ("order_id","sku","quantity","unit_price") VALUES ($1,$2,$3,$4) RETURNING "id"
INSERT INTO "order_lines" ("order_id","sku","quantity","unit_price") VALUES ($1,$2,$3,$4),($5,$6,$7,$8) RETURNING "id"
-- Writes.CreateMany
INSERT INTO "order_lines" ("order_id","sku","quantity","unit_price") VALUES ($1,$2,$3,$4),($5,$6,$7,$8) RETURNING "id"
-- Writes.CreateMap
INSERT INTO "tags" ("code","label") VALUES ($1,$2)
-- Writes.CreateOrAdd
INSERT INTO "order_lines" ("order_id","sku","quantity","unit_price","id") VALUES ($1,$2,$3,$4,$5) ON CONFLICT ("id") DO UPDATE SET "quantity"=order_lines.quantity + $6 RETURNING "id"
-- Writes.CreateOrIgnore
INSERT INTO "tags" ("code","label") VALUES ($1,$2) ON CONFLICT DO NOTHING
-- Writes.CreateOrUpdateAll
INSERT INTO "orders" ("created_at","updated_at","deleted_at","customer_id","status","total","placed_at","remark","id") VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9) ON CONFLICT ("id") DO UPDATE SET "updated_at"=$10,"deleted_at"="excluded"."deleted_at","customer_id"="excluded"."customer_id","status"="excluded"."status","total"="excluded"."total","placed_at"="excluded"."placed_at","remark"="excluded"."remark" RETURNING "id"
-- Writes.CreateOrUpdateColumns
INSERT INTO "tags" ("code","label") VALUES ($1,$2) ON CONFLICT ("code") DO UPDATE SET "label"="excluded"."label"
-- Writes.CreateSelected
INSERT INTO "customers" ("created_at","updated_at","name","email") VALUES ($1,$2,$3,$4) RETURNING "id"
-- Writes.CreateWithChildren
INSERT INTO "customers" ("created_at","updated_at","deleted_at","name","email","phone","active","address_city","address_zip_code") VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9) ON CONFLICT DO NOTHING RETURNING "id"
INSERT INTO "order_lines" ("order_id","sku","quantity","unit_price") VALUES ($1,$2,$3,$4),($5,$6,$7,$8) ON CONFLICT ("id") DO UPDATE SET "order_id"="excluded"."order_id" RETURNING "id"
INSERT INTO "order_tags" ("order_id","tag_code") VALUES ($1,$2) ON CONFLICT DO NOTHING
INSERT INTO "orders" ("created_at","updated_at","deleted_at","customer_id","status","total","placed_at","remark") VALUES ($1,$2,$3,$4,$5,$6,$7,$8) RETURNING "id"
INSERT INTO "tags" ("code","label") VALUES ($1,$2) ON CONFLICT DO NOTHING
-- Writes.CreateWithDefault
INSERT INTO "product_reviews" ("order_id","body","rating","created_at") VALUES ($1,$2,$3,$4) RETURNING "token","id"
INSERT INTO "product_reviews" ("order_id","body","rating","created_at","token") VALUES ($1,$2,$3,$4,$5) RETURNING "token","id"
-- Writes.CreateWithKey
INSERT INTO "orders" ("created_at","updated_at","deleted_at","customer_id","status","total","placed_at","remark") VALUES ($1,$2,$3,$4,$5,$6,$7,$8) RETURNING "id"
INSERT INTO "orders" ("created_at","updated_at","deleted_at","customer_id","status","total","placed_at","remark","id") VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9) RETURNING "id"
-- Writes.CreateWithoutChildren
INSERT INTO "orders" ("created_at","updated_at","deleted_at","customer_id","status","total","placed_at","remark") VALUES ($1,$2,$3,$4,$5,$6,$7,$8) RETURNING "id"
-- Writes.Delete
UPDATE "orders" SET "deleted_at"=$1 WHERE "orders"."id" = $2 AND "orders"."deleted_at" IS NULL
-- Writes.DeleteForever
DELETE FROM "orders" WHERE id = $1
-- Writes.DeleteIf
UPDATE "orders" SET "deleted_at"=$1 WHERE total = $2 AND "orders"."deleted_at" IS NULL
UPDATE "orders" SET "deleted_at"=$1 WHERE total = $2 AND status = $3 AND "orders"."deleted_at" IS NULL
-- Writes.DeleteLoaded
UPDATE "orders" SET "deleted_at"=$1 WHERE "orders"."id" = $2 AND "orders"."deleted_at" IS NULL
-- Writes.DeleteMany
DELETE FROM "order_lines" WHERE "order_lines"."id" = $1
DELETE FROM "order_lines" WHERE "order_lines"."id" IN ($1,$2)
-- Writes.DeleteRow
DELETE FROM "order_lines" WHERE order_id = $1 AND sku = $2
-- Writes.DeleteWhere
UPDATE "orders" SET "deleted_at"=$1 WHERE status = $2 AND "orders"."deleted_at" IS NULL
-- Writes.Exec
UPDATE orders SET status = $1 WHERE id IN ($2)
UPDATE orders SET status = $1 WHERE id IN ($2,$3)
UPDATE orders SET status = $1 WHERE id IN (NULL)
-- Writes.FirstOrCreate
INSERT INTO "customers" ("created_at","updated_at","deleted_at","name","email","phone","active","address_city","address_zip_code") VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9) RETURNING "id"
SELECT * FROM "customers" WHERE "customers"."email" = $1 AND "customers"."deleted_at" IS NULL ORDER BY "customers"."id" LIMIT $2
-- Writes.FirstOrCreateAssign
INSERT INTO "tags" ("code","label") VALUES ($1,$2)
SELECT * FROM "tags" WHERE code = $1 ORDER BY "tags"."code" LIMIT $2
UPDATE "tags" SET "label"=$1 WHERE code = $2 AND "code" = $3
-- Writes.FirstOrInit
SELECT * FROM "tags" WHERE "tags"."code" = $1 ORDER BY "tags"."code" LIMIT $2
-- Writes.GenericCreate
INSERT INTO "tags" ("code","label") VALUES ($1,$2)
-- Writes.GenericUpdate
UPDATE "orders" SET "status"=$1,"updated_at"=$2 WHERE id = $3 AND "orders"."deleted_at" IS NULL
-- Writes.Save
INSERT INTO "orders" ("created_at","updated_at","deleted_at","customer_id","status","total","placed_at","remark") VALUES ($1,$2,$3,$4,$5,$6,$7,$8) RETURNING "id"
INSERT INTO "orders" ("created_at","updated_at","deleted_at","customer_id","status","total","placed_at","remark","id") VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9) ON CONFLICT ("id") DO UPDATE SET "updated_at"=$10,"deleted_at"="excluded"."deleted_at","customer_id"="excluded"."customer_id","status"="excluded"."status","total"="excluded"."total","placed_at"="excluded"."placed_at","remark"="excluded"."remark" RETURNING "id"
UPDATE "orders" SET "created_at"=$1,"updated_at"=$2,"deleted_at"=$3,"customer_id"=$4,"status"=$5,"total"=$6,"placed_at"=$7,"remark"=$8 WHERE "orders"."deleted_at" IS NULL AND "id" = $9
-- Writes.SaveLoaded
INSERT INTO "orders" ("created_at","updated_at","deleted_at","customer_id","status","total","placed_at","remark","id") VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9) ON CONFLICT ("id") DO UPDATE SET "updated_at"=$10,"deleted_at"="excluded"."deleted_at","customer_id"="excluded"."customer_id","status"="excluded"."status","total"="excluded"."total","placed_at"="excluded"."placed_at","remark"="excluded"."remark" RETURNING "id"
SELECT * FROM "orders" WHERE id = $1 AND "orders"."deleted_at" IS NULL ORDER BY "orders"."id" LIMIT $2
UPDATE "orders" SET "created_at"=$1,"updated_at"=$2,"deleted_at"=$3,"customer_id"=$4,"status"=$5,"total"=$6,"placed_at"=$7,"remark"=$8 WHERE "orders"."deleted_at" IS NULL AND "id" = $9
-- Writes.SaveMany
INSERT INTO "tags" ("code","label") VALUES ($1,$2),($3,$4) ON CONFLICT ("code") DO UPDATE SET "label"="excluded"."label"
-- Writes.Transaction
INSERT INTO "product_reviews" ("order_id","body","rating","created_at") VALUES ($1,$2,$3,$4) RETURNING "token","id"
SELECT * FROM "orders" WHERE id = $1 AND "orders"."deleted_at" IS NULL ORDER BY "orders"."id" LIMIT $2 FOR UPDATE
UPDATE "orders" SET "status"=$1,"updated_at"=$2 WHERE "orders"."deleted_at" IS NULL AND "id" = $3
-- Writes.TransactionInside
DELETE FROM "order_lines" WHERE "order_lines"."id" = $1
ROLLBACK TO SAVEPOINT sp
SAVEPOINT sp
-- Writes.UpdateAll
UPDATE "orders" SET "total"=$1,"updated_at"=$2 WHERE "orders"."deleted_at" IS NULL
-- Writes.UpdateByModel
UPDATE "orders" SET "remark"=$1,"updated_at"=$2 WHERE "orders"."deleted_at" IS NULL AND "id" = $3
-- Writes.UpdateColumn
UPDATE "orders" SET "total"=total + $1 WHERE id = $2 AND "orders"."deleted_at" IS NULL
-- Writes.UpdateColumnOfOne
UPDATE "orders" SET "status"=$1,"updated_at"=$2 WHERE id = $3 AND "orders"."deleted_at" IS NULL
-- Writes.UpdateExpr
UPDATE "order_lines" SET "quantity"=quantity - $1 WHERE id = $2
-- Writes.UpdateReturning
UPDATE "orders" SET "status"=$1,"updated_at"=$2 WHERE status = $3 AND "orders"."deleted_at" IS NULL RETURNING *
-- Writes.UpdateSubquery
UPDATE "orders" SET "total"=(SELECT SUM(quantity * unit_price) FROM "order_lines" WHERE order_id = orders.id),"updated_at"=$1 WHERE id = $2 AND "orders"."deleted_at" IS NULL
-- Writes.UpdateTable
UPDATE "orders" SET "total"=$1 WHERE id = $2
-- Writes.UpdatesMap
UPDATE "orders" SET "remark"=$1,"status"=$2,"total"=$3,"updated_at"=$4 WHERE id = $5 AND "orders"."deleted_at" IS NULL
-- Writes.UpdatesMapIf
UPDATE "customers" SET "active"=$1,"name"=$2,"phone"=$3,"updated_at"=$4 WHERE id = $5 AND "customers"."deleted_at" IS NULL
UPDATE "customers" SET "active"=$1,"phone"=$2,"updated_at"=$3 WHERE id = $4 AND "customers"."deleted_at" IS NULL
UPDATE "customers" SET "name"=$1,"phone"=$2,"updated_at"=$3 WHERE id = $4 AND "customers"."deleted_at" IS NULL
UPDATE "customers" SET "phone"=$1,"updated_at"=$2 WHERE id = $3 AND "customers"."deleted_at" IS NULL
-- Writes.UpdatesOwn
UPDATE "customers" SET "updated_at"=$1,"active"=$2 WHERE "customers"."deleted_at" IS NULL AND "id" = $3
UPDATE "customers" SET "updated_at"=$1,"name"=$2,"active"=$3 WHERE "customers"."deleted_at" IS NULL AND "id" = $4
-- Writes.UpdatesSelected
UPDATE "orders" SET "updated_at"=$1,"total"=$2,"remark"=$3 WHERE id = $4 AND "orders"."deleted_at" IS NULL
-- Writes.UpdatesStruct
UPDATE "orders" SET "updated_at"=$1,"status"=$2 WHERE id = $3 AND "orders"."deleted_at" IS NULL
UPDATE "orders" SET "updated_at"=$1,"status"=$2,"remark"=$3 WHERE id = $4 AND "orders"."deleted_at" IS NULL
UPDATE "orders" SET "updated_at"=$1,"status"=$2,"total"=$3 WHERE id = $4 AND "orders"."deleted_at" IS NULL
UPDATE "orders" SET "updated_at"=$1,"status"=$2,"total"=$3,"remark"=$4 WHERE id = $5 AND "orders"."deleted_at" IS NULL
-- More.ClauseConditions
SELECT * FROM "orders" WHERE ("status" = $1 OR "total" >= $2) AND "remark" <> $3 AND "remark" LIKE $4 AND "orders"."deleted_at" IS NULL
-- More.CollectedKeys
SELECT * FROM "order_lines" WHERE order_id IN ($1)
SELECT * FROM "order_lines" WHERE order_id IN (NULL)
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL
-- More.CollectedRows
INSERT INTO "order_lines" ("order_id","sku","quantity","unit_price") VALUES ($1,$2,$3,$4) RETURNING "id"
INSERT INTO "order_lines" ("order_id","sku","quantity","unit_price") VALUES ($1,$2,$3,$4),($5,$6,$7,$8) RETURNING "id"
INSERT INTO "order_lines" ("order_id","sku","quantity","unit_price") VALUES ($1,$2,$3,$4),($5,$6,$7,$8),($9,$10,$11,$12) RETURNING "id"
-- More.CountAfterFind
SELECT * FROM "orders" WHERE total > $1 AND "orders"."deleted_at" IS NULL LIMIT $2 OFFSET $3
SELECT count(*) FROM "orders" WHERE total > $1 AND "orders"."deleted_at" IS NULL 
-- More.CreateOnce
INSERT INTO "coupons" ("code","deleted_at") VALUES ($1,$2) RETURNING "id"
SELECT * FROM "customers" WHERE email = $1 AND "customers"."deleted_at" IS NULL ORDER BY "customers"."id" LIMIT $2
-- More.GivenAway
SELECT * FROM "coupons" WHERE "coupons"."id" = $1 AND "coupons"."deleted_at" = $2 ORDER BY "coupons"."id" LIMIT $3
-- More.GroupOfGroups
SELECT * FROM "orders" WHERE ((status = $1 AND (total > $2 OR total < $3)) OR (remark = $4 AND customer_id = $5)) AND "orders"."deleted_at" IS NULL
-- More.HavingTwice
SELECT "status",count(*) AS count FROM "orders" WHERE "orders"."deleted_at" IS NULL GROUP BY "status","customer_id" HAVING count(*) > $1 AND (sum(total) > $2 OR sum(total) < $3)
-- More.Hook
INSERT INTO "vouchers" ("id","code","is_deleted","deleted_at") VALUES ($1,$2,$3,$4)
-- More.JoinSubquery
SELECT "orders"."id","orders"."total" FROM "orders" JOIN (SELECT "order_id" FROM "order_lines" WHERE quantity > $1 GROUP BY "order_id") AS big ON big.order_id = orders.id WHERE orders.total > $2
-- More.LimitedDelete
DELETE FROM "order_lines" WHERE quantity = $1
-- More.Locked
SELECT * FROM "coupons" WHERE "coupons"."id" = $1 AND "coupons"."deleted_at" = $2 ORDER BY "coupons"."id" LIMIT $3 FOR UPDATE
-- More.ModelDelete
UPDATE "orders" SET "deleted_at"=$1 WHERE status = $2 AND "orders"."deleted_at" IS NULL
UPDATE "orders" SET "deleted_at"=$1 WHERE status = $2 AND "orders"."id" = $3 AND "orders"."deleted_at" IS NULL
-- More.NestedJoin
SELECT "order_lines"."id","order_lines"."order_id","order_lines"."sku","order_lines"."quantity","order_lines"."unit_price","Order"."id" AS "Order__id","Order"."created_at" AS "Order__created_at","Order"."updated_at" AS "Order__updated_at","Order"."deleted_at" AS "Order__deleted_at","Order"."customer_id" AS "Order__customer_id","Order"."status" AS "Order__status","Order"."total" AS "Order__total","Order"."placed_at" AS "Order__placed_at","Order"."remark" AS "Order__remark","Order__Customer"."id" AS "Order__Customer__id","Order__Customer"."created_at" AS "Order__Customer__created_at","Order__Customer"."updated_at" AS "Order__Customer__updated_at","Order__Customer"."deleted_at" AS "Order__Customer__deleted_at","Order__Customer"."name" AS "Order__Customer__name","Order__Customer"."email" AS "Order__Customer__email","Order__Customer"."phone" AS "Order__Customer__phone","Order__Customer"."active" AS "Order__Customer__active","Order__Customer"."address_city" AS "Order__Customer__address_city","Order__Customer"."address_zip_code" AS "Order__Customer__address_zip_code" FROM "order_lines" LEFT JOIN "orders" "Order" ON "order_lines"."order_id" = "Order"."id" AND "Order"."deleted_at" IS NULL LEFT JOIN "customers" "Order__Customer" ON "Order"."customer_id" = "Order__Customer"."id" AND "Order__Customer"."deleted_at" IS NULL WHERE Order__Customer.name = $1
-- More.NotLocked
SELECT * FROM "coupons" WHERE "coupons"."id" = $1 AND "coupons"."deleted_at" = $2 ORDER BY "coupons"."id" LIMIT $3
-- More.NotStruct
SELECT * FROM "orders" WHERE ("orders"."customer_id" <> $1 AND "orders"."status" <> $2) AND "orders"."id" NOT IN ($3,$4) AND "orders"."deleted_at" IS NULL
-- More.NotText
SELECT * FROM "orders" WHERE NOT (status = $1 OR total = $2) AND "remark" <> $3 AND "orders"."deleted_at" IS NULL
-- More.OrFirst
SELECT * FROM "orders" WHERE (status = $1 AND total > $2) AND "orders"."deleted_at" IS NULL
-- More.OrMap
SELECT * FROM "orders" WHERE (total > $1 OR ("orders"."remark" = $2 AND "orders"."status" = $3)) AND "orders"."deleted_at" IS NULL
-- More.OrderByMany
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL ORDER BY "total" DESC,"orders"."id"
-- More.PluginDelete
UPDATE "coupons" SET "deleted_at"=$1 WHERE id = $2 AND "coupons"."deleted_at" = $3
-- More.PluginFind
SELECT * FROM "coupons" WHERE (code = $1 OR code = $2) AND "coupons"."deleted_at" = $3
-- More.PluginFlag
UPDATE "vouchers" SET "is_deleted"=$1,"deleted_at"=$2 WHERE code = $3 AND "vouchers"."is_deleted" = $4
-- More.PluginUpdate
UPDATE "coupons" SET "code"=$1 WHERE id = $2 AND "coupons"."deleted_at" = $3
-- More.PreloadNestedCondition
SELECT * FROM "customers" WHERE "customers"."deleted_at" IS NULL
SELECT * FROM "order_lines" WHERE "order_lines"."order_id" = $1 ORDER BY sku
SELECT * FROM "orders" WHERE "orders"."customer_id" = $1 AND "orders"."deleted_at" IS NULL
-- More.PreloadOfJoin
SELECT "orders"."id","orders"."created_at","orders"."updated_at","orders"."deleted_at","orders"."customer_id","orders"."status","orders"."total","orders"."placed_at","orders"."remark","Customer"."id" AS "Customer__id","Customer"."created_at" AS "Customer__created_at","Customer"."updated_at" AS "Customer__updated_at","Customer"."deleted_at" AS "Customer__deleted_at","Customer"."name" AS "Customer__name","Customer"."email" AS "Customer__email","Customer"."phone" AS "Customer__phone","Customer"."active" AS "Customer__active","Customer"."address_city" AS "Customer__address_city","Customer"."address_zip_code" AS "Customer__address_zip_code" FROM "orders" LEFT JOIN "customers" "Customer" ON "orders"."customer_id" = "Customer"."id" AND "Customer"."deleted_at" IS NULL WHERE "orders"."deleted_at" IS NULL
SELECT * FROM "order_lines" WHERE "order_lines"."order_id" = $1 AND quantity > $2
SELECT * FROM "profiles" WHERE "profiles"."customer_id" = $1
-- More.PreloadUnscoped
SELECT * FROM "customers"
SELECT * FROM "orders" WHERE "orders"."customer_id" = $1
-- More.SaveHook
INSERT INTO "vouchers" ("id","code","is_deleted","deleted_at") VALUES ($1,$2,$3,$4)
-- More.SaveOne
INSERT INTO "customers" ("created_at","updated_at","deleted_at","name","email","phone","active","address_city","address_zip_code") VALUES ($1,$2,$3,$4,$5,$6,$7,$8,$9) RETURNING "id"
INSERT INTO "profiles" ("motto","customer_id") VALUES ($1,$2) ON CONFLICT ("customer_id") DO UPDATE SET "customer_id"="excluded"."customer_id" RETURNING "customer_id"
-- More.SaveSelected
UPDATE "orders" SET "updated_at"=$1,"status"=$2,"total"=$3 WHERE "orders"."deleted_at" IS NULL AND "id" = $4
-- More.SchemaTable
SELECT * FROM "archive"."orders" WHERE total > $1
-- More.SecondTry
SELECT * FROM "customers" WHERE email = $1 AND "customers"."deleted_at" IS NULL ORDER BY "customers"."id" LIMIT $2
SELECT * FROM "customers" WHERE name = $1 AND "customers"."deleted_at" IS NULL ORDER BY "customers"."id" LIMIT $2
-- More.SelectSubquery
SELECT id, (SELECT SUM(quantity) FROM "order_lines" WHERE order_id = orders.id) AS total FROM "orders" WHERE status = $1 AND "orders"."deleted_at" IS NULL
-- More.Shadowed
SELECT * FROM "orders" WHERE "orders"."deleted_at" IS NULL
SELECT * FROM "orders" WHERE status = $1 AND total > $2 AND "orders"."deleted_at" IS NULL
-- More.TypedList
SELECT * FROM "orders" WHERE status IN ($1,$2) AND "status" = ($3,$4) AND "orders"."deleted_at" IS NULL
-- More.UpdateColumnsStruct
UPDATE "orders" SET "total"=$1 WHERE id = $2 AND "orders"."deleted_at" IS NULL
-- More.UpdateLoaded
SELECT * FROM "orders" WHERE "orders"."id" = $1 AND "orders"."deleted_at" IS NULL ORDER BY "orders"."id" LIMIT $2
UPDATE "orders" SET "updated_at"=$1,"status"=$2 WHERE "orders"."deleted_at" IS NULL AND "id" = $3
UPDATE "orders" SET "updated_at"=$1,"status"=$2,"remark"=$3 WHERE "orders"."deleted_at" IS NULL AND "id" = $4
-- More.UpdateOmit
UPDATE "orders" SET "status"=$1 WHERE id = $2 AND "orders"."deleted_at" IS NULL
-- More.UpdatePointer
UPDATE "orders" SET "updated_at"=$1 WHERE "orders"."deleted_at" IS NULL AND "id" = $2
UPDATE "orders" SET "updated_at"=$1,"total"=$2 WHERE "orders"."deleted_at" IS NULL AND "id" = $3
-- More.UpdateSelectMap
UPDATE "orders" SET "status"=$1,"updated_at"=$2 WHERE id = $3 AND "orders"."deleted_at" IS NULL
-- Checks.AfterFind
SELECT * FROM "watcheds" WHERE "watcheds"."id" = $1 ORDER BY "watcheds"."id" LIMIT $2
UPDATE seen SET n = n + 1
-- Checks.Allowed
SELECT * FROM "goods" ORDER BY age
SELECT * FROM "goods" ORDER BY id
SELECT * FROM "goods" ORDER BY kind DESC
-- Checks.Batches
INSERT INTO "entries" ("text") VALUES ($1) RETURNING "id"
SELECT * FROM "memos" WHERE id > $1 AND "memos"."deleted_at" IS NULL ORDER BY "memos"."id" LIMIT $2
-- Checks.BeginDefer
DELETE FROM "goods" WHERE "goods"."id" = $1
INSERT INTO "entries" ("text") VALUES ($1) RETURNING "id"
-- Checks.BigHelper
SELECT * FROM "memos" WHERE text = $1 AND "memos"."deleted_at" IS NULL ORDER BY id desc LIMIT $2
UPDATE each SET n = $1
UPDATE none SET n = 1
-- Checks.BigHelperMake
SELECT * FROM "memos" WHERE text = $1 AND "memos"."deleted_at" IS NULL ORDER BY id desc LIMIT $2
UPDATE each SET n = $1
-- Checks.BigHelperOne
SELECT * FROM "memos" WHERE text = $1 AND "memos"."deleted_at" IS NULL ORDER BY id desc LIMIT $2
UPDATE "memos" SET "text"=$1,"updated_at"=$2 WHERE "memos"."deleted_at" IS NULL AND "id" = $3
UPDATE none SET n = 1
-- Checks.BigHelperVar
SELECT * FROM "memos" WHERE text = $1 AND "memos"."deleted_at" IS NULL ORDER BY id desc LIMIT $2
UPDATE each SET n = $1
UPDATE none SET n = 1
-- Checks.BreakInKnown
UPDATE known SET a = 1
-- Checks.Builder
SELECT * FROM goods WHERE 1=1
SELECT * FROM goods WHERE 1=1 AND age = $1
SELECT * FROM goods WHERE 1=1 AND kind = $1
SELECT * FROM goods WHERE 1=1 AND kind = $1 AND age = $2
-- Checks.Channel
UPDATE ch SET n = $1
-- Checks.Collected
UPDATE none SET n = 1
UPDATE some SET n = 1
-- Checks.Collected2
UPDATE none SET n = 1
UPDATE some SET n = 1
-- Checks.Conds
SELECT * FROM "goods"
SELECT * FROM "goods" WHERE age = $1
SELECT * FROM "goods" WHERE kind = $1
SELECT * FROM "goods" WHERE kind = $1 AND age = $2
-- Checks.ConflictList
INSERT INTO "memos" ("text","created_at","updated_at","deleted_at") VALUES ($1,$2,$3,$4) ON CONFLICT ("id") DO UPDATE SET "text"=$5 RETURNING "id"
INSERT INTO "memos" ("text","created_at","updated_at","deleted_at") VALUES ($1,$2,$3,$4) ON CONFLICT ("id") DO UPDATE SET "updated_at"=$5,"text"="excluded"."text","deleted_at"="excluded"."deleted_at" RETURNING "id"
INSERT INTO "memos" ("text","created_at","updated_at","deleted_at") VALUES ($1,$2,$3,$4) RETURNING "id"
-- Checks.CopyArgument
INSERT INTO "memos" ("text","created_at","updated_at","deleted_at") VALUES ($1,$2,$3,$4) RETURNING "id"
-- Checks.CopyElements
INSERT INTO "goods" ("vendor_id","kind","age") VALUES ($1,$2,$3),($4,$5,$6) RETURNING "id"
-- Checks.CopyParam
INSERT INTO "crates" ("code","amount") VALUES ($1,$2) RETURNING "id"
UPDATE "crates" SET "code"=$1 WHERE "id" = $2
-- Checks.CopyPointer
INSERT INTO "crates" ("code","amount") VALUES ($1,$2) RETURNING "id"
INSERT INTO "crates" ("code","amount","id") VALUES ($1,$2,$3) ON CONFLICT ("id") DO UPDATE SET "code"="excluded"."code","amount"="excluded"."amount" RETURNING "id"
UPDATE "crates" SET "code"=$1,"amount"=$2 WHERE "id" = $3
-- Checks.CountFind
SELECT * FROM "goods" ORDER BY age desc LIMIT $1 OFFSET $2
SELECT * FROM "goods" WHERE kind = $1 ORDER BY age desc LIMIT $2 OFFSET $3
SELECT count(*) FROM "goods"
SELECT count(*) FROM "goods" WHERE kind = $1
-- Checks.CountOrder
SELECT * FROM "memos" WHERE "memos"."deleted_at" IS NULL ORDER BY text
SELECT count(*) FROM "memos" WHERE "memos"."deleted_at" IS NULL
SELECT count(*) FROM "memos" WHERE "memos"."deleted_at" IS NULL LIMIT $1
-- Checks.Counts
SELECT COUNT("name") FROM "vendors" WHERE "vendors"."deleted_at" IS NULL
SELECT COUNT(DISTINCT("name")) FROM "vendors" WHERE "vendors"."deleted_at" IS NULL
SELECT count(*) FROM "vendors" WHERE "vendors"."deleted_at" IS NULL
SELECT count(*) FROM "vendors" WHERE "vendors"."deleted_at" IS NULL GROUP BY "name"
SELECT count(*) FROM "vendors" WHERE level = 1
-- Checks.CreateAssoc
INSERT INTO "labels" ("word") VALUES ($1) ON CONFLICT DO NOTHING RETURNING "id"
INSERT INTO "labels" ("word","id") VALUES ($1,$2) ON CONFLICT DO NOTHING RETURNING "id"
INSERT INTO "vendor_tags" ("vendor_id","label_id") VALUES ($1,$2) ON CONFLICT DO NOTHING
INSERT INTO "vendors" ("created_at","updated_at","deleted_at","name","level","active","market_id") VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING "id"
UPDATE "vendors" SET "level"=$1,"updated_at"=$2 WHERE level = 1 AND "vendors"."deleted_at" IS NULL
UPDATE "vendors" SET "level"=$1,"updated_at"=$2 WHERE level = 1 AND "vendors"."deleted_at" IS NULL AND "id" = $3
UPDATE "vendors" SET "updated_at"=$1 WHERE "vendors"."deleted_at" IS NULL AND "id" = $2
-- Checks.CreateByHelper
INSERT INTO "vendors" ("created_at","updated_at","deleted_at","name","level","active","market_id") VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING "id"
UPDATE "vendors" SET "level"=$1,"updated_at"=$2 WHERE "vendors"."deleted_at" IS NULL AND "id" = $3
-- Checks.CreateDeleteModel
DELETE FROM "vendors" WHERE "vendors"."id" = $1
INSERT INTO "vendors" ("created_at","updated_at","deleted_at","name","level","active","market_id") VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING "id"
UPDATE "vendors" SET "deleted_at"=$1 WHERE "vendors"."id" = $2 AND "vendors"."deleted_at" IS NULL
-- Checks.CreateIfZero
INSERT INTO "vendors" ("created_at","updated_at","deleted_at","name","level","active","market_id") VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING "id"
UPDATE made SET n = 1
UPDATE notmade SET n = 1
-- Checks.CreateList
INSERT INTO "memos" ("text","created_at","updated_at","deleted_at") VALUES ($1,$2,$3,$4) RETURNING "id"
-- Checks.CreateNested
INSERT INTO "goods" ("vendor_id","kind","age") VALUES ($1,$2,$3),($4,$5,$6) ON CONFLICT ("id") DO UPDATE SET "vendor_id"="excluded"."vendor_id" RETURNING "id"
INSERT INTO "labels" ("word") VALUES ($1) ON CONFLICT DO NOTHING RETURNING "id"
INSERT INTO "licenses" ("vendor_id","serial") VALUES ($1,$2) ON CONFLICT ("id") DO UPDATE SET "vendor_id"="excluded"."vendor_id" RETURNING "id"
INSERT INTO "markets" ("title","region_id") VALUES ($1,$2) ON CONFLICT DO NOTHING RETURNING "id"
INSERT INTO "regions" ("label") VALUES ($1) ON CONFLICT DO NOTHING RETURNING "id"
INSERT INTO "vendor_tags" ("vendor_id","label_id") VALUES ($1,$2) ON CONFLICT DO NOTHING
INSERT INTO "vendors" ("created_at","updated_at","deleted_at","name","level","active","market_id") VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING "id"
-- Checks.CreateOmit
INSERT INTO "licenses" ("vendor_id","serial") VALUES ($1,$2) ON CONFLICT ("id") DO UPDATE SET "vendor_id"="excluded"."vendor_id" RETURNING "id"
INSERT INTO "vendors" ("created_at","updated_at","deleted_at","name","level","active","market_id") VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING "id"
-- Checks.CreateSaveModel
INSERT INTO "vendors" ("created_at","updated_at","deleted_at","name","level","active","market_id") VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING "id"
INSERT INTO "vendors" ("created_at","updated_at","deleted_at","name","level","active","market_id","id") VALUES ($1,$2,$3,$4,$5,$6,$7,$8) ON CONFLICT ("id") DO UPDATE SET "updated_at"=$9,"deleted_at"="excluded"."deleted_at","name"="excluded"."name","level"="excluded"."level","active"="excluded"."active","market_id"="excluded"."market_id" RETURNING "id"
UPDATE "vendors" SET "created_at"=$1,"updated_at"=$2,"deleted_at"=$3,"name"=$4,"level"=$5,"active"=$6,"market_id"=$7 WHERE "vendors"."deleted_at" IS NULL AND "id" = $8
-- Checks.CreateTake
INSERT INTO "vendors" ("created_at","updated_at","deleted_at","name","level","active","market_id") VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING "id"
SELECT * FROM "goods" WHERE "goods"."vendor_id" = $1
SELECT * FROM "vendors" WHERE "vendors"."deleted_at" IS NULL AND "vendors"."id" = $1 ORDER BY "vendors"."id" LIMIT $2
SELECT * FROM "vendors" WHERE "vendors"."deleted_at" IS NULL ORDER BY "vendors"."id" LIMIT $1
SELECT * FROM "vendors" WHERE "vendors"."id" = $1 AND "vendors"."deleted_at" IS NULL ORDER BY "vendors"."id" LIMIT $2
-- Checks.CreateThen
DELETE FROM "crates" WHERE "crates"."id" = $1
INSERT INTO "crates" ("code","amount") VALUES ($1,$2) RETURNING "id"
UPDATE "crates" SET "amount"=$1 WHERE "id" = $2
-- Checks.CreateThenModelKey
INSERT INTO "vendors" ("created_at","updated_at","deleted_at","name","level","active","market_id") VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING "id"
UPDATE "vendors" SET "level"=$1,"updated_at"=$2 WHERE "vendors"."deleted_at" IS NULL AND "id" = $3
-- Checks.CreateThenPlainKey
INSERT INTO "memos" ("text","created_at","updated_at","deleted_at") VALUES ($1,$2,$3,$4) RETURNING "id"
UPDATE "memos" SET "text"=$1,"updated_at"=$2 WHERE "memos"."deleted_at" IS NULL AND "id" = $3
-- Checks.CreateThenSave
INSERT INTO "crates" ("code","amount") VALUES ($1,$2) RETURNING "id"
INSERT INTO "crates" ("code","amount","id") VALUES ($1,$2,$3) ON CONFLICT ("id") DO UPDATE SET "code"="excluded"."code","amount"="excluded"."amount" RETURNING "id"
UPDATE "crates" SET "code"=$1,"amount"=$2 WHERE "id" = $3
-- Checks.CreatedTogether
INSERT INTO "markets" ("title","region_id") VALUES ($1,$2) RETURNING "id"
INSERT INTO "markets" ("title","region_id","id") VALUES ($1,$2,$3) ON CONFLICT DO NOTHING RETURNING "id"
INSERT INTO "vendors" ("created_at","updated_at","deleted_at","name","level","active","market_id") VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING "id"
SELECT * FROM "markets" WHERE "markets"."title" = $1 ORDER BY "markets"."id" LIMIT $2
SELECT * FROM "vendors" WHERE "vendors"."market_id" = $1 AND "vendors"."deleted_at" IS NULL ORDER BY "vendors"."id" LIMIT $2
-- Checks.DeleteFunc
DELETE FROM "goods" WHERE "goods"."id" = $1
SELECT * FROM "goods"
-- Checks.Deletes
DELETE FROM "goods" WHERE "goods"."id" = $1
DELETE FROM "goods" WHERE "goods"."id" IN ($1,$2)
DELETE FROM "memos" WHERE text = $1
UPDATE "memos" SET "deleted_at"=$1 WHERE "memos"."id" = $2 AND "memos"."deleted_at" IS NULL
UPDATE "memos" SET "deleted_at"=$1 WHERE id IN ($2) AND "memos"."deleted_at" IS NULL
UPDATE "memos" SET "deleted_at"=$1 WHERE id IN ($2,$3) AND "memos"."deleted_at" IS NULL
UPDATE "memos" SET "deleted_at"=$1 WHERE id IN (NULL) AND "memos"."deleted_at" IS NULL
-- Checks.Double
UPDATE "clerks" SET "name"=$1 WHERE "id" = $2
-- Checks.DoubleCreate
INSERT INTO "clerks" ("name") VALUES ($1) RETURNING "id"
INSERT INTO "clerks" ("name","id") VALUES ($1,$2) RETURNING "id"
-- Checks.DoubleDelete
DELETE FROM "clerks" WHERE "clerks"."id" = $1
-- Checks.DoubleFirst
SELECT * FROM "clerks" ORDER BY "clerks"."id" LIMIT $1
SELECT * FROM "clerks" WHERE "clerks"."id" = $1 ORDER BY "clerks"."id" LIMIT $2
-- Checks.DoublePointer
SELECT * FROM "memos" WHERE "memos"."id" = $1 AND "memos"."deleted_at" IS NULL ORDER BY "memos"."id" LIMIT $2
UPDATE "memos" SET "text"=$1,"updated_at"=$2 WHERE "memos"."deleted_at" IS NULL AND "id" = $3
-- Checks.DoubleSave
INSERT INTO "clerks" ("name") VALUES ($1) RETURNING "id"
INSERT INTO "clerks" ("name","id") VALUES ($1,$2) ON CONFLICT ("id") DO UPDATE SET "name"="excluded"."name" RETURNING "id"
UPDATE "clerks" SET "name"=$1 WHERE "id" = $2
-- Checks.DoubleTruck
DELETE FROM "trucks" WHERE "trucks"."id" = $1
UPDATE "trucks" SET "name"=$1 WHERE "id" = $2
-- Checks.Element
INSERT INTO "goods" ("vendor_id","kind","age","id") VALUES ($1,$2,$3,$4) ON CONFLICT ("id") DO UPDATE SET "vendor_id"="excluded"."vendor_id" RETURNING "id"
SELECT * FROM "goods" WHERE "goods"."vendor_id" = $1
SELECT * FROM "vendors" WHERE "vendors"."deleted_at" IS NULL
UPDATE "vendors" SET "level"=$1,"updated_at"=$2 WHERE "vendors"."deleted_at" IS NULL AND "id" = $3
-- Checks.ErrorLater
INSERT INTO "goods" ("vendor_id","kind","age") VALUES ($1,$2,$3) RETURNING "id"
INSERT INTO "goods" ("vendor_id","kind","age","id") VALUES ($1,$2,$3,$4) RETURNING "id"
UPDATE "goods" SET "age"=$1 WHERE id = $2
-- Checks.FilledByHelper
SELECT * FROM "memos" WHERE text = $1 AND "memos"."deleted_at" IS NULL
UPDATE "entries" SET "text"=$1 WHERE id = $2
-- Checks.FindInList
INSERT INTO "memos" ("text","created_at","updated_at","deleted_at") VALUES ($1,$2,$3,$4) RETURNING "id"
SELECT * FROM "memos" WHERE "memos"."deleted_at" IS NULL
-- Checks.FindNotFound
INSERT INTO "memos" ("text","created_at","updated_at","deleted_at") VALUES ($1,$2,$3,$4) RETURNING "id"
SELECT * FROM "memos" WHERE text = $1 AND "memos"."deleted_at" IS NULL
-- Checks.FirstIsNotFound
INSERT INTO "visits" ("page","updated_at") VALUES ($1,$2) RETURNING "id"
SELECT * FROM "visits" WHERE page = $1 ORDER BY "visits"."id" LIMIT $2
UPDATE "visits" SET "page"=$1,"updated_at"=$2 WHERE "id" = $3
-- Checks.FirstOrCreate
INSERT INTO "memos" ("text","created_at","updated_at","deleted_at","id") VALUES ($1,$2,$3,$4,$5) RETURNING "id"
SELECT * FROM "memos" WHERE "memos"."deleted_at" IS NULL ORDER BY "memos"."id" LIMIT $1
SELECT * FROM "memos" WHERE "memos"."text" = $1 AND "memos"."deleted_at" IS NULL ORDER BY "memos"."id" LIMIT $2
-- Checks.FirstOrCreateAssign
INSERT INTO "goods" ("vendor_id","kind","age") VALUES ($1,$2,$3) RETURNING "id"
SELECT * FROM "goods" WHERE vendor_id = $1 ORDER BY "goods"."id" LIMIT $2
UPDATE "goods" SET "kind"=$1 WHERE vendor_id = $2 AND "id" = $3
-- Checks.FirstOrCreateThen
INSERT INTO "vendors" ("created_at","updated_at","deleted_at","name","level","active","market_id") VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING "id"
SELECT * FROM "vendors" WHERE name = $1 AND "vendors"."deleted_at" IS NULL ORDER BY "vendors"."id" LIMIT $2
UPDATE "vendors" SET "level"=$1,"updated_at"=$2 WHERE "vendors"."deleted_at" IS NULL AND "id" = $3
-- Checks.FirstRound
UPDATE first SET n = 1
UPDATE others SET n = 1
-- Checks.FullBatch
INSERT INTO "full" ("vendor_id","kind","age") VALUES ($1,$2,$3),($4,$5,$6) RETURNING "id"
INSERT INTO "rest" ("vendor_id","kind","age") VALUES ($1,$2,$3) RETURNING "id"
-- Checks.Generic
SELECT * FROM "memos" WHERE "memos"."id" = $1 AND "memos"."deleted_at" IS NULL ORDER BY "memos"."id" LIMIT $2
UPDATE "memos" SET "deleted_at"=$1 WHERE "memos"."id" = $2 AND "memos"."deleted_at" IS NULL
-- Checks.Generics
INSERT INTO "memos" ("text","created_at","updated_at","deleted_at") VALUES ($1,$2,$3,$4) RETURNING "id"
SELECT * FROM "memos" WHERE text = $1 AND "memos"."deleted_at" IS NULL ORDER BY "memos"."id" LIMIT $2
UPDATE "memos" SET "deleted_at"=$1 WHERE id = $2 AND "memos"."deleted_at" IS NULL
UPDATE "memos" SET "text"=$1,"updated_at"=$2 WHERE id = $3 AND "memos"."deleted_at" IS NULL
-- Checks.Global
UPDATE "memos" SET "deleted_at"=$1 WHERE 1 = 1 AND "memos"."deleted_at" IS NULL
-- Checks.Hooks
DELETE FROM "entries" WHERE text = $1
DELETE FROM "watcheds" WHERE "watcheds"."id" = $1
INSERT INTO "entries" ("text") VALUES ($1) RETURNING "id"
INSERT INTO "watcheds" ("text","hits") VALUES ($1,$2) RETURNING "id"
UPDATE "watcheds" SET "hits"=$1,"text"=$2 WHERE id = $3
-- Checks.Ignored
INSERT INTO "memos" ("text","created_at","updated_at","deleted_at") VALUES ($1,$2,$3,$4) RETURNING "id"
INSERT INTO "memos" ("text","created_at","updated_at","deleted_at","id") VALUES ($1,$2,$3,$4,$5) ON CONFLICT ("id") DO UPDATE SET "updated_at"=$6,"text"="excluded"."text","deleted_at"="excluded"."deleted_at" RETURNING "id"
SELECT * FROM "memos" WHERE "memos"."deleted_at" IS NULL ORDER BY "memos"."id" LIMIT $1
UPDATE "memos" SET "text"=$1,"created_at"=$2,"updated_at"=$3,"deleted_at"=$4 WHERE "memos"."deleted_at" IS NULL AND "id" = $5
-- Checks.Init
INSERT INTO "memos" ("text","created_at","updated_at","deleted_at") VALUES ($1,$2,$3,$4) RETURNING "id"
INSERT INTO "memos" ("text","created_at","updated_at","deleted_at","id") VALUES ($1,$2,$3,$4,$5) ON CONFLICT ("id") DO UPDATE SET "updated_at"=$6,"text"="excluded"."text","deleted_at"="excluded"."deleted_at" RETURNING "id"
SELECT * FROM "memos" WHERE "memos"."deleted_at" IS NULL ORDER BY "memos"."id" LIMIT $1
SELECT * FROM "memos" WHERE "memos"."text" = $1 AND "memos"."deleted_at" IS NULL ORDER BY "memos"."id" LIMIT $2
UPDATE "memos" SET "text"=$1,"created_at"=$2,"updated_at"=$3,"deleted_at"=$4 WHERE "memos"."deleted_at" IS NULL AND "id" = $5
-- Checks.Inline
SELECT * FROM "memos" WHERE "memos"."id" = $1 AND "memos"."deleted_at" IS NULL ORDER BY "memos"."id" LIMIT $2
SELECT * FROM "memos" WHERE "memos"."text" = $1 AND "memos"."deleted_at" IS NULL LIMIT $2
SELECT * FROM "memos" WHERE (text = $1 OR text = $2) AND "memos"."deleted_at" IS NULL ORDER BY "memos"."id" DESC LIMIT $3
SELECT * FROM "memos" WHERE id = $1 AND "memos"."deleted_at" IS NULL ORDER BY "memos"."id" LIMIT $2
-- Checks.Interface
UPDATE moved SET n = 1
UPDATE moved SET n = 2
-- Checks.Joins
SELECT "vendors"."id","vendors"."created_at","vendors"."updated_at","vendors"."deleted_at","vendors"."name","vendors"."level","vendors"."active","vendors"."market_id","Market"."id" AS "Market__id","Market"."title" AS "Market__title","Market"."region_id" AS "Market__region_id" FROM "vendors" LEFT JOIN "markets" "Market" ON "vendors"."market_id" = "Market"."id" JOIN goods ON goods.vendor_id = vendors.id AND goods.kind = $1 WHERE Market.title = $2 AND "vendors"."deleted_at" IS NULL GROUP BY "vendors"."id"
SELECT "vendors"."id","vendors"."created_at","vendors"."updated_at","vendors"."deleted_at","vendors"."name","vendors"."level","vendors"."active","vendors"."market_id","Market"."id" AS "Market__id","Market"."title" AS "Market__title","Market"."region_id" AS "Market__region_id" FROM "vendors" LEFT JOIN "markets" "Market" ON "vendors"."market_id" = "Market"."id" WHERE Market.title = $1 AND "vendors"."deleted_at" IS NULL
SELECT * FROM "labels" WHERE "labels"."id" = $1
SELECT * FROM "vendor_tags" WHERE "vendor_tags"."vendor_id" = $1
SELECT count(*) FROM "vendors" LEFT JOIN "markets" "Market" ON "vendors"."market_id" = "Market"."id" WHERE "vendors"."deleted_at" IS NULL
-- Checks.Labelled
SELECT * FROM "goods" WHERE "goods"."vendor_id" = $1
SELECT * FROM "vendors" WHERE "vendors"."deleted_at" IS NULL
UPDATE c SET n = 1
UPDATE d SET n = 1
-- Checks.Leak
SELECT * FROM "memos" WHERE id > $1 AND text = $2 AND "memos"."deleted_at" IS NULL AND text = $3 ORDER BY id LIMIT $4
SELECT * FROM "memos" WHERE id > $1 AND text = $2 AND "memos"."deleted_at" IS NULL ORDER BY id
-- Checks.Like
SELECT * FROM "memos" WHERE (text LIKE $1 OR id = $2) AND id > $3 AND "memos"."deleted_at" IS NULL ORDER BY id desc 
SELECT * FROM "memos" WHERE id > $1 AND "memos"."deleted_at" IS NULL ORDER BY id desc 
-- Checks.LoadSave
INSERT INTO "memos" ("text","created_at","updated_at","deleted_at","id") VALUES ($1,$2,$3,$4,$5) ON CONFLICT ("id") DO UPDATE SET "updated_at"=$6,"text"="excluded"."text","deleted_at"="excluded"."deleted_at" RETURNING "id"
SELECT * FROM "memos" WHERE "memos"."id" = $1 AND "memos"."deleted_at" IS NULL ORDER BY "memos"."id" LIMIT $2
UPDATE "memos" SET "text"=$1,"created_at"=$2,"updated_at"=$3,"deleted_at"=$4 WHERE "memos"."deleted_at" IS NULL AND "id" = $5
-- Checks.Loaded
DELETE FROM "crates" WHERE "crates"."id" = $1
INSERT INTO "crates" ("code","amount","id") VALUES ($1,$2,$3) ON CONFLICT ("id") DO UPDATE SET "code"="excluded"."code","amount"="excluded"."amount" RETURNING "id"
SELECT * FROM "crates" WHERE "crates"."id" = $1 ORDER BY "crates"."id" LIMIT $2
UPDATE "crates" SET "code"=$1,"amount"=$2 WHERE "id" = $3
-- Checks.Local
DELETE FROM "clerks" WHERE "clerks"."id" = $1
SELECT * FROM "clerks" WHERE "clerks"."id" = $1 ORDER BY "clerks"."id" LIMIT $2
UPDATE "clerks" SET "name"=$1 WHERE "id" = $2
-- Checks.Lock
SELECT * FROM "memos" WHERE "memos"."id" = $1 AND "memos"."deleted_at" IS NULL ORDER BY "memos"."id" LIMIT $2 FOR UPDATE
-- Checks.Loop
INSERT INTO "entries" ("text") VALUES ($1) RETURNING "id"
SELECT 'done'
SELECT * FROM "goods"
-- Checks.LoopCreate
INSERT INTO "vendors" ("created_at","updated_at","deleted_at","name","level","active","market_id") VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING "id"
UPDATE "vendors" SET "level"=$1 WHERE "vendors"."deleted_at" IS NULL AND "id" = $2
-- Checks.Loops
SELECT * FROM "goods" WHERE id <> $1 AND id <> $2
UPDATE tried SET n = 1
-- Checks.Map
SELECT * FROM "vendors" WHERE "vendors"."level" IN ($1,$2) AND "vendors"."deleted_at" IS NULL
SELECT * FROM "vendors" WHERE "vendors"."market_id" IS NULL AND "vendors"."deleted_at" IS NULL
SELECT * FROM "vendors" WHERE "vendors"."name" = $1 AND "vendors"."deleted_at" IS NULL
SELECT * FROM "vendors" WHERE ("vendors"."market_id" = $1 AND "vendors"."name" = $2) AND "vendors"."deleted_at" IS NULL
-- Checks.MapInMap
UPDATE known SET n = 1
-- Checks.MapOfPlain
SELECT * FROM "memos" WHERE "memos"."deleted_at" IS NULL
UPDATE "memos" SET "text"=$1,"updated_at"=$2 WHERE "memos"."deleted_at" IS NULL AND "id" = $3
-- Checks.MapOfRows
SELECT * FROM "vendors" WHERE "vendors"."deleted_at" IS NULL
UPDATE "vendors" SET "level"=$1,"updated_at"=$2 WHERE "vendors"."deleted_at" IS NULL AND "id" = $3
-- Checks.ModelKey
UPDATE "memos" SET "text"=$1,"updated_at"=$2 WHERE "memos"."deleted_at" IS NULL AND "id" = $3
-- Checks.ModelReuse
SELECT * FROM "memos" WHERE text = $1 AND "memos"."deleted_at" IS NULL AND id > $2
SELECT count(*) FROM "memos" WHERE text = $1 AND "memos"."deleted_at" IS NULL
-- Checks.Named
SELECT * FROM "memos" WHERE "memos"."id" = $1 AND "memos"."deleted_at" IS NULL ORDER BY "memos"."id" LIMIT $2
UPDATE "memos" SET "text"=$1,"updated_at"=$2 WHERE "memos"."deleted_at" IS NULL AND "id" = $3
-- Checks.Nested
ROLLBACK TO SAVEPOINT sp
SAVEPOINT sp
UPDATE one SET n = 1
UPDATE outside SET n = 1
UPDATE two SET n = 1
-- Checks.NilMap
UPDATE nothing SET n = 1
UPDATE something SET n = 1
-- Checks.NoAssignFresh
SELECT * FROM "memos" WHERE "memos"."deleted_at" IS NULL
-- Checks.NoAssignShared
SELECT * FROM "memos" WHERE id > $1 AND "memos"."deleted_at" IS NULL
SELECT * FROM "memos" WHERE id > $1 AND text = $2 AND "memos"."deleted_at" IS NULL
-- Checks.NumberStoresItself
UPDATE "visits" SET "page"=$1,"updated_at"=$2 WHERE id = $3
-- Checks.OneBranch
SELECT * FROM "memos" WHERE "memos"."deleted_at" IS NULL
SELECT * FROM "memos" WHERE text = $1 AND "memos"."deleted_at" IS NULL
-- Checks.OneDeeper
SELECT * FROM "memos" WHERE text = $1 AND "memos"."deleted_at" IS NULL ORDER BY id desc LIMIT $2
UPDATE "memos" SET "text"=$1,"updated_at"=$2 WHERE "memos"."deleted_at" IS NULL AND "id" = $3
UPDATE none SET n = 1
-- Checks.Open
INSERT INTO "markets" ("title","region_id") VALUES ($1,$2) ON CONFLICT DO NOTHING RETURNING "id"
INSERT INTO "markets" ("title","region_id","id") VALUES ($1,$2,$3) ON CONFLICT DO NOTHING RETURNING "id"
UPDATE "vendors" SET "name"=$1,"updated_at"=$2 WHERE "vendors"."deleted_at" IS NULL AND "id" = $3
-- Checks.OpenPlain
INSERT INTO "markets" ("title","region_id") VALUES ($1,$2) ON CONFLICT DO NOTHING RETURNING "id"
INSERT INTO "markets" ("title","region_id","id") VALUES ($1,$2,$3) ON CONFLICT DO NOTHING RETURNING "id"
UPDATE "vendors" SET "name"=$1,"updated_at"=$2 WHERE "vendors"."deleted_at" IS NULL AND "id" = $3
-- Checks.Options
SELECT * FROM "goods"
SELECT * FROM "goods" LIMIT $1
-- Checks.OrFlat
SELECT * FROM "vendors" WHERE (active = $1 OR name = $2) AND "vendors"."deleted_at" IS NULL
SELECT * FROM "vendors" WHERE active = $1 AND "vendors"."deleted_at" IS NULL
-- Checks.OrGroup
SELECT * FROM "vendors" WHERE active = $1 AND (name = $2 OR level = $3) AND "vendors"."deleted_at" IS NULL
SELECT * FROM "vendors" WHERE active = $1 AND name = $2 AND "vendors"."deleted_at" IS NULL
-- Checks.Pages
SELECT * FROM "goods" ORDER BY id
SELECT * FROM "goods" WHERE id > $1 ORDER BY id
UPDATE pages SET n = 1
-- Checks.Param
SELECT * FROM "memos" WHERE "memos"."deleted_at" IS NULL AND "memos"."id" = $1 ORDER BY "memos"."id" LIMIT $2
SELECT * FROM "memos" WHERE "memos"."deleted_at" IS NULL ORDER BY "memos"."id" LIMIT $1
-- Checks.PointerZero
SELECT * FROM "vendors" WHERE "vendors"."deleted_at" IS NULL
SELECT * FROM "vendors" WHERE ("vendors"."level" = $1 AND "vendors"."active" = $2) AND "vendors"."deleted_at" IS NULL
UPDATE "vendors" SET "updated_at"=$1,"level"=$2,"market_id"=$3 WHERE id = 1 AND "vendors"."deleted_at" IS NULL
UPDATE "vendors" SET "updated_at"=$1,"market_id"=$2 WHERE id = 1 AND "vendors"."deleted_at" IS NULL
-- Checks.PreloadSave
INSERT INTO "goods" ("vendor_id","kind","age","id") VALUES ($1,$2,$3,$4) ON CONFLICT ("id") DO UPDATE SET "vendor_id"="excluded"."vendor_id" RETURNING "id"
INSERT INTO "vendors" ("created_at","updated_at","deleted_at","name","level","active","market_id","id") VALUES ($1,$2,$3,$4,$5,$6,$7,$8) ON CONFLICT ("id") DO UPDATE SET "updated_at"=$9,"deleted_at"="excluded"."deleted_at","name"="excluded"."name","level"="excluded"."level","active"="excluded"."active","market_id"="excluded"."market_id" RETURNING "id"
SELECT * FROM "goods" WHERE "goods"."vendor_id" = $1
SELECT * FROM "vendors" WHERE "vendors"."id" = $1 AND "vendors"."deleted_at" IS NULL ORDER BY "vendors"."id" LIMIT $2
UPDATE "vendors" SET "created_at"=$1,"updated_at"=$2,"deleted_at"=$3,"name"=$4,"level"=$5,"active"=$6,"market_id"=$7 WHERE "vendors"."deleted_at" IS NULL AND "id" = $8
-- Checks.PreloadSaveOne
INSERT INTO "licenses" ("vendor_id","serial","id") VALUES ($1,$2,$3) ON CONFLICT ("id") DO UPDATE SET "vendor_id"="excluded"."vendor_id" RETURNING "id"
INSERT INTO "vendors" ("created_at","updated_at","deleted_at","name","level","active","market_id","id") VALUES ($1,$2,$3,$4,$5,$6,$7,$8) ON CONFLICT ("id") DO UPDATE SET "updated_at"=$9,"deleted_at"="excluded"."deleted_at","name"="excluded"."name","level"="excluded"."level","active"="excluded"."active","market_id"="excluded"."market_id" RETURNING "id"
SELECT * FROM "licenses" WHERE "licenses"."vendor_id" = $1
SELECT * FROM "vendors" WHERE "vendors"."id" = $1 AND "vendors"."deleted_at" IS NULL ORDER BY "vendors"."id" LIMIT $2
UPDATE "vendors" SET "created_at"=$1,"updated_at"=$2,"deleted_at"=$3,"name"=$4,"level"=$5,"active"=$6,"market_id"=$7 WHERE "vendors"."deleted_at" IS NULL AND "id" = $8
-- Checks.PreloadUpdateOne
INSERT INTO "goods" ("vendor_id","kind","age","id") VALUES ($1,$2,$3,$4) ON CONFLICT ("id") DO UPDATE SET "vendor_id"="excluded"."vendor_id" RETURNING "id"
SELECT * FROM "goods" WHERE "goods"."vendor_id" = $1
SELECT * FROM "vendors" WHERE "vendors"."id" = $1 AND "vendors"."deleted_at" IS NULL ORDER BY "vendors"."id" LIMIT $2
UPDATE "vendors" SET "level"=$1,"updated_at"=$2 WHERE "vendors"."deleted_at" IS NULL AND "id" = $3
-- Checks.PreloadUpdates
INSERT INTO "goods" ("vendor_id","kind","age","id") VALUES ($1,$2,$3,$4) ON CONFLICT ("id") DO UPDATE SET "vendor_id"="excluded"."vendor_id" RETURNING "id"
SELECT * FROM "goods" WHERE "goods"."vendor_id" = $1
SELECT * FROM "vendors" WHERE "vendors"."id" = $1 AND "vendors"."deleted_at" IS NULL ORDER BY "vendors"."id" LIMIT $2
UPDATE "vendors" SET "updated_at"=$1,"level"=$2 WHERE "vendors"."deleted_at" IS NULL AND "id" = $3
-- Checks.Promoted
INSERT INTO "crates" ("code","amount") VALUES ($1,$2) RETURNING "id"
INSERT INTO "crates" ("code","amount","id") VALUES ($1,$2,$3) ON CONFLICT ("id") DO UPDATE SET "code"="excluded"."code","amount"="excluded"."amount" RETURNING "id"
UPDATE "crates" SET "code"=$1,"amount"=$2 WHERE "id" = $3
-- Checks.PromotedParam
INSERT INTO "crates" ("code","amount") VALUES ($1,$2) RETURNING "id"
INSERT INTO "crates" ("code","amount","id") VALUES ($1,$2,$3) ON CONFLICT ("id") DO UPDATE SET "code"="excluded"."code","amount"="excluded"."amount" RETURNING "id"
UPDATE "crates" SET "code"=$1,"amount"=$2 WHERE "id" = $3
-- Checks.Recover
INSERT INTO "entries" ("text") VALUES ($1) RETURNING "id"
UPDATE fine SET n = 1
-- Checks.Restore
UPDATE "memos" SET "deleted_at"=$1,"updated_at"=$2 WHERE id = $3
UPDATE "memos" SET "text"=CONCAT(text, $1) WHERE id = $2 AND "memos"."deleted_at" IS NULL
-- Checks.Rows
SELECT * FROM "goods" WHERE age > 1
UPDATE each SET n = 1
-- Checks.SamePointer
UPDATE "memos" SET "text"=$1,"updated_at"=$2 WHERE "memos"."deleted_at" IS NULL AND "id" = $3
-- Checks.SameVariable
SELECT * FROM "goods" WHERE "goods"."id" = $1 AND "goods"."id" = $2 ORDER BY "goods"."id" LIMIT $3
SELECT * FROM "goods" WHERE "goods"."id" = $1 ORDER BY "goods"."id" LIMIT $2
-- Checks.SameVariableTwice
SELECT * FROM "goods" WHERE "goods"."id" = $1 AND "goods"."id" = $2 ORDER BY "goods"."id" LIMIT $3
SELECT * FROM "goods" WHERE "goods"."id" = $1 ORDER BY "goods"."id" LIMIT $2
-- Checks.SaveList
INSERT INTO "memos" ("text","created_at","updated_at","deleted_at","id") VALUES ($1,$2,$3,$4,$5),($6,$7,$8,$9,$10) ON CONFLICT ("id") DO UPDATE SET "updated_at"=$11,"text"="excluded"."text","deleted_at"="excluded"."deleted_at" RETURNING "id"
-- Checks.SaveThen
INSERT INTO "vendors" ("created_at","updated_at","deleted_at","name","level","active","market_id") VALUES ($1,$2,$3,$4,$5,$6,$7) RETURNING "id"
UPDATE "vendors" SET "level"=$1,"updated_at"=$2 WHERE "vendors"."deleted_at" IS NULL AND "id" = $3
-- Checks.Scoped
SELECT * FROM "goods" WHERE age < $1
SELECT * FROM "goods" WHERE age < $1 AND kind = $2
SELECT count(*) FROM "goods" WHERE age < $1
-- Checks.Scopes
SELECT * FROM "goods" LIMIT $1
SELECT * FROM "goods" LIMIT $1 OFFSET $2
SELECT * FROM "goods" WHERE age > $1 LIMIT $2
SELECT * FROM "goods" WHERE age > $1 LIMIT $2 OFFSET $3
-- Checks.SeenBefore
UPDATE again SET n = 1
UPDATE once SET n = 1
-- Checks.Session
SELECT * FROM "memos" WHERE id > $1 AND text = $2 AND "memos"."deleted_at" IS NULL
SELECT * FROM "memos" WHERE id > $1 AND text = $2 AND "memos"."deleted_at" IS NULL ORDER BY id
-- Checks.Sessions
INSERT INTO "watcheds" ("text","hits") VALUES ($1,$2) RETURNING "id"
SELECT * FROM "memos" WHERE "memos"."deleted_at" IS NULL
SELECT * FROM "memos" WHERE id > 1 AND "memos"."deleted_at" IS NULL
UPDATE "memos" SET "text"=$1,"updated_at"=$2 WHERE "memos"."deleted_at" IS NULL
-- Checks.SetThenSave
INSERT INTO "goods" ("vendor_id","kind","age") VALUES ($1,$2,$3) ON CONFLICT ("id") DO UPDATE SET "vendor_id"="excluded"."vendor_id" RETURNING "id"
INSERT INTO "goods" ("vendor_id","kind","age","id") VALUES ($1,$2,$3,$4) ON CONFLICT ("id") DO UPDATE SET "vendor_id"="excluded"."vendor_id" RETURNING "id"
INSERT INTO "vendors" ("created_at","updated_at","deleted_at","name","level","active","market_id","id") VALUES ($1,$2,$3,$4,$5,$6,$7,$8) ON CONFLICT ("id") DO UPDATE SET "updated_at"=$9,"deleted_at"="excluded"."deleted_at","name"="excluded"."name","level"="excluded"."level","active"="excluded"."active","market_id"="excluded"."market_id" RETURNING "id"
SELECT * FROM "vendors" WHERE "vendors"."id" = $1 AND "vendors"."deleted_at" IS NULL ORDER BY "vendors"."id" LIMIT $2
UPDATE "vendors" SET "created_at"=$1,"updated_at"=$2,"deleted_at"=$3,"name"=$4,"level"=$5,"active"=$6,"market_id"=$7 WHERE "vendors"."deleted_at" IS NULL AND "id" = $8
-- Checks.Setting
INSERT INTO "settings" ("once","data","stamp","amount") VALUES ($1,$2,$3,$4) RETURNING "kind","id"
INSERT INTO "settings" ("once","data","stamp","amount","id") VALUES ($1,$2,$3,$4,$5) ON CONFLICT ("id") DO UPDATE SET "stamp"=$6,"data"="excluded"."data","amount"="excluded"."amount" RETURNING "kind","id"
UPDATE "settings" SET "amount"=$1,"stamp"=$2 WHERE "id" = $3
UPDATE "settings" SET "data"=$1,"stamp"=$2,"amount"=$3,"kind"=$4 WHERE "id" = $5
-- Checks.Short
SELECT * FROM "memos" WHERE "id" IN ($1,$2) AND "memos"."deleted_at" IS NULL
SELECT * FROM "memos" WHERE "memos"."id" = $1 AND "memos"."deleted_at" IS NULL
SELECT * FROM "memos" WHERE "memos"."id" IN ($1,$2) AND "memos"."deleted_at" IS NULL
SELECT * FROM "memos" WHERE "text" = $1 AND "memos"."deleted_at" IS NULL
-- Checks.Single
UPDATE "clerks" SET "name"=$1 WHERE "id" = $2
-- Checks.Small
SELECT "name" FROM "vendors" WHERE "vendors"."deleted_at" IS NULL
SELECT "vendors"."id","vendors"."created_at","vendors"."updated_at","vendors"."deleted_at","vendors"."active","vendors"."market_id" FROM "vendors" WHERE "vendors"."deleted_at" IS NULL
SELECT "vendors"."id","vendors"."name" FROM "vendors" WHERE level = 1 AND "vendors"."deleted_at" IS NULL
SELECT DISTINCT "name" FROM "vendors" WHERE "vendors"."deleted_at" IS NULL ORDER BY name
-- Checks.StartedBefore
UPDATE next SET n = 1
UPDATE start SET n = 1
-- Checks.StoresItself
INSERT INTO "signs" ("words") VALUES ($1) RETURNING "id"
-- Checks.Switch
SELECT * FROM "goods" ORDER BY age, kind
SELECT * FROM "goods" ORDER BY age, kind DESC
SELECT * FROM "goods" ORDER BY id
SELECT * FROM "goods" ORDER BY id DESC
SELECT * FROM "goods" ORDER BY id, kind
SELECT * FROM "goods" ORDER BY id, kind DESC
-- Checks.TextDecides
SELECT * FROM "goods" ORDER BY age DESC
SELECT * FROM "goods" ORDER BY id
SELECT * FROM "goods" ORDER BY kind DESC
SELECT 1 FROM goods
SELECT 1 FROM goods WHERE age > 1
-- Checks.Tx
INSERT INTO "entries" ("text") VALUES ($1) RETURNING "id"
UPDATE "memos" SET "text"=$1,"updated_at"=$2 WHERE id = $3 AND "memos"."deleted_at" IS NULL
-- Checks.TxHelper
UPDATE in_tx SET n = 1
-- Checks.Unexported
INSERT INTO "envelopes" ("size") VALUES ($1)
SELECT * FROM "envelopes"
-- Checks.UpdatesNoModel
UPDATE "memos" SET "text"=$1,"updated_at"=$2 WHERE "memos"."deleted_at" IS NULL AND "id" = $3
-- Checks.UpdatesSelect
UPDATE "vendors" SET "updated_at"=$1,"name"=$2,"active"=$3 WHERE id = $4 AND "vendors"."deleted_at" IS NULL
-- Checks.UpdatesStruct
UPDATE "vendors" SET "updated_at"=$1 WHERE id = $2 AND "vendors"."deleted_at" IS NULL
UPDATE "vendors" SET "updated_at"=$1,"active"=$2 WHERE id = $3 AND "vendors"."deleted_at" IS NULL
UPDATE "vendors" SET "updated_at"=$1,"name"=$2 WHERE id = $3 AND "vendors"."deleted_at" IS NULL
UPDATE "vendors" SET "updated_at"=$1,"name"=$2,"active"=$3 WHERE id = $4 AND "vendors"."deleted_at" IS NULL
-- Checks.Upsert
INSERT INTO "memos" ("text","created_at","updated_at","deleted_at") VALUES ($1,$2,$3,$4) RETURNING "id"
SELECT * FROM "memos" WHERE text = $1 AND "memos"."deleted_at" IS NULL ORDER BY "memos"."id" LIMIT $2
UPDATE "memos" SET "deleted_at"=$1,"text"=$2,"updated_at"=$3 WHERE "memos"."deleted_at" IS NULL AND "id" = $4
-- Checks.Validate
INSERT INTO "entries" ("text") VALUES ($1) RETURNING "id"
INSERT INTO "memos" ("text","created_at","updated_at","deleted_at") VALUES ($1,$2,$3,$4) RETURNING "id"
-- Checks.ZeroInside
INSERT INTO "shelves" ("name","rack_id") VALUES ($1,$2) RETURNING "id"
-- Checks.ZeroStruct
SELECT * FROM "vendors" WHERE "vendors"."deleted_at" IS NULL
SELECT * FROM "vendors" WHERE "vendors"."level" = $1 AND "vendors"."deleted_at" IS NULL
SELECT * FROM "vendors" WHERE "vendors"."name" = $1 AND "vendors"."deleted_at" IS NULL
SELECT * FROM "vendors" WHERE ("vendors"."name" = $1 AND "vendors"."level" = $2) AND "vendors"."deleted_at" IS NULL
