-- Selects.adjusted
SELECT orders.id FROM orders
-- Selects.adjustedTables
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders INNER JOIN customers ON customers.id = orders.buyer_id
-- Selects.all
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders
-- Selects.allButOne
SELECT orders.id, orders.status, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders
-- Selects.any
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.id = ?
-- Selects.batched
SELECT orders.id, orders.note FROM orders WHERE TRUE AND (orders.id > ?) ORDER BY orders.id ASC LIMIT 50
-- Selects.byId
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.id = ?
-- Selects.conditionAsValue
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.id = ?
-- Selects.copied
SELECT orders.id FROM orders
SELECT orders.id FROM orders WHERE orders.id = ?
-- Selects.countColumn
SELECT COUNT(orders.id) FROM orders
-- Selects.counted
SELECT COUNT(*) FROM orders
-- Selects.countedDistinct
SELECT COUNT(*) FROM (SELECT DISTINCT orders.status orders_status FROM orders) subquery
-- Selects.countedGroups
SELECT COUNT(*) FROM (SELECT orders.status orders_status, SUM(orders.total) exp0 FROM orders GROUP BY orders.status) subquery
-- Selects.countedPage
SELECT COUNT(*) FROM (SELECT orders.id orders_id FROM orders LIMIT 5) subquery
-- Selects.countedSome
SELECT COUNT(*) FROM orders WHERE orders.id > ?
-- Selects.distinct
SELECT DISTINCT orders.status FROM orders
-- Selects.dual
SELECT 'a'
-- Selects.fetchSize
SELECT orders.id FROM orders
-- Selects.first
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.id = ?
-- Selects.forEach
SELECT orders.id FROM orders
-- Selects.grouped
SELECT orders.status, COUNT(orders.id) FROM orders GROUP BY orders.status
-- Selects.having
SELECT orders.status, SUM(orders.total) FROM orders GROUP BY orders.status, orders.buyer_id HAVING SUM(orders.total) > ?
-- Selects.havingAndMore
SELECT orders.status FROM orders GROUP BY orders.status HAVING ((COUNT(orders.id) > ?) AND (MAX(orders.total) < ?)) OR (MIN(orders.total) = ?)
-- Selects.isEmpty
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.id = ? LIMIT 1
-- Selects.isThere
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.id = ? LIMIT 1
-- Selects.limitTwice
SELECT orders.id FROM orders LIMIT 5
-- Selects.limited
SELECT orders.id FROM orders LIMIT 10
-- Selects.locked
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.id = ? FOR UPDATE
-- Selects.loop
SELECT orders.id FROM orders
-- Selects.maxOf
SELECT MAX(orders.id) FROM orders
-- Selects.notLocked
SELECT orders.id FROM orders
-- Selects.nullsFirst
SELECT orders.id FROM orders ORDER BY orders.note ASC NULLS FIRST
-- Selects.nullsFirstDown
SELECT orders.id FROM orders ORDER BY orders.note DESC NULLS FIRST
-- Selects.nullsLast
SELECT orders.id FROM orders ORDER BY orders.note DESC NULLS LAST
-- Selects.nullsLastUp
SELECT orders.id FROM orders ORDER BY orders.note ASC NULLS LAST
-- Selects.ofList
SELECT orders.id, orders.total FROM orders
-- Selects.offsetZero
SELECT orders.id FROM orders LIMIT 20
-- Selects.ordered
SELECT orders.id FROM orders ORDER BY orders.placed_at DESC
-- Selects.orderedByOne
SELECT orders.id FROM orders ORDER BY orders.placed_at ASC
-- Selects.orderedByTwo
SELECT orders.id FROM orders ORDER BY orders.status ASC, orders.id DESC
-- Selects.orderedTwice
SELECT orders.id FROM orders ORDER BY orders.status ASC, orders.id DESC
-- Selects.paged
SELECT orders.id FROM orders ORDER BY orders.id ASC LIMIT 20 OFFSET 40
-- Selects.shared
SELECT orders.id FROM orders FOR SHARE
-- Selects.skipsLockedMySql
SELECT orders.id FROM orders FOR UPDATE SKIP LOCKED
-- Selects.skipsLockedPostgres
SELECT orders.id FROM orders FOR UPDATE OF orders SKIP LOCKED
-- Selects.some
SELECT orders.id, orders.status FROM orders
-- Selects.tableAsValue
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.status = ?
-- Selects.twice
SELECT orders.id FROM orders
-- Selects.withComment
/* report */ SELECT orders.id FROM orders
-- Selects.withoutTable
SELECT 1
-- Joins.aliased
SELECT o.id, o.status FROM orders o WHERE o.id = ? ORDER BY o.placed_at ASC
-- Joins.aliasedAll
SELECT o.id, o.status, o.note, o.buyer_id, o.total, o.is_open, o.placed_at FROM orders o
-- Joins.aliasedColumn
SELECT customers."name" n FROM customers GROUP BY n ORDER BY n ASC
-- Joins.aliasedField
SELECT orders.buyer_id, SUM(orders.total) total_sum FROM orders GROUP BY orders.buyer_id ORDER BY total_sum DESC
-- Joins.counted
SELECT COUNT(*) FROM orders INNER JOIN customers ON customers.id = orders.buyer_id
-- Joins.countedDistinct
SELECT COUNT(*) FROM (SELECT DISTINCT orders.id orders_id, customers.id customers_id FROM orders INNER JOIN customers ON customers.id = orders.buyer_id) subquery
-- Joins.cross
SELECT customers."name", tags."label" FROM customers CROSS JOIN tags
-- Joins.fromSubquery
SELECT newest.id, newest.status FROM (SELECT orders.id, orders.status FROM orders ORDER BY orders.id DESC LIMIT 5) newest WHERE newest.status = ?
-- Joins.full
SELECT customers."name", orders.id FROM customers FULL JOIN orders ON customers.id = orders.buyer_id
-- Joins.inner
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at, customers.id, customers."name", customers.email, customers.city FROM orders INNER JOIN customers ON customers.id = orders.buyer_id
-- Joins.joinQuery
SELECT customers."name" FROM customers INNER JOIN (SELECT orders.buyer_id FROM orders WHERE orders.is_open = ?) q0 ON (q0.buyer_id = customers.id)
-- Joins.left
SELECT customers."name", orders.id FROM customers LEFT JOIN orders ON customers.id = orders.buyer_id
-- Joins.leftOnLambdas
SELECT orders.id FROM orders LEFT JOIN customers ON orders.buyer_id = customers.id
-- Joins.leftWithMore
SELECT orders.id FROM orders LEFT JOIN customers ON orders.buyer_id = customers.id AND (customers.city = ?)
-- Joins.lines
SELECT order_lines.order_id, order_lines.sku, order_lines.quantity, order_lines.price, orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM order_lines LEFT JOIN orders ON orders.id = order_lines.order_id WHERE order_lines.order_id = ?
-- Joins.linked
SELECT orders.id, tags."label" FROM orders INNER JOIN order_tags ON orders.id = order_tags.order_id INNER JOIN tags ON tags.id = order_tags.tag_id
-- Joins.ofJoin
SELECT customers."name" FROM customers INNER JOIN (orders INNER JOIN order_lines ON orders.id = order_lines.order_id) ON customers.id = orders.buyer_id
-- Joins.on
SELECT orders.id, customers."name" FROM orders LEFT JOIN customers ON orders.buyer_id = customers.id
-- Joins.onBoth
SELECT orders.id FROM orders INNER JOIN order_lines ON orders.id = order_lines.order_id AND (order_lines.quantity > ?)
-- Joins.onCondition
SELECT orders.id FROM orders LEFT JOIN order_lines ON ((order_lines.order_id = orders.id) AND (order_lines.quantity > ?))
-- Joins.onLambdas
SELECT orders.id, stock.amount FROM orders INNER JOIN stock ON orders.note = stock.sku
-- Joins.onNamed
SELECT orders.id FROM orders INNER JOIN customers ON orders.buyer_id = customers.id
-- Joins.optional
SELECT orders.id FROM orders
SELECT orders.id FROM orders INNER JOIN customers ON orders.buyer_id = customers.id WHERE customers.city = ?
-- Joins.right
SELECT customers."name", orders.id FROM customers RIGHT JOIN orders ON customers.id = orders.buyer_id
-- Joins.subquery
SELECT customers."name", sums.buyer_id FROM customers INNER JOIN (SELECT orders.buyer_id, SUM(orders.total) s FROM orders GROUP BY orders.buyer_id) sums ON customers.id = sums.buyer_id
-- Joins.subqueryField
SELECT customers."name", sums.s FROM customers LEFT JOIN (SELECT orders.buyer_id, SUM(orders.total) s FROM orders GROUP BY orders.buyer_id) sums ON customers.id = sums.buyer_id WHERE sums.s > ?
-- Joins.three
SELECT customers."name", order_lines.sku FROM orders INNER JOIN customers ON customers.id = orders.buyer_id INNER JOIN order_lines ON orders.id = order_lines.order_id
-- Joins.twiceTheSame
SELECT "a"."name", b."name" FROM customers "a" CROSS JOIN customers b WHERE "a".city = b.city
-- Joins.withItself
SELECT reviews."text", parents."text" FROM reviews LEFT JOIN reviews parents ON reviews.parent_id = parents.id
-- Unions.aliased
SELECT all_ids.id FROM (SELECT orders.id FROM orders UNION SELECT tags.id FROM tags) all_ids
-- Unions.counted
SELECT COUNT(*) FROM (SELECT orders.id FROM orders UNION SELECT tags.id FROM tags) subquery
-- Unions.ofFunctions
SELECT MAX(orders.id) exp0 FROM orders UNION SELECT MIN(orders.id) FROM orders
-- Unions.three
SELECT orders.id FROM orders UNION SELECT tags.id FROM tags UNION SELECT customers.id FROM customers
-- Unions.union
SELECT orders.id FROM orders WHERE orders.is_open = ? UNION SELECT coupons.percent FROM coupons
-- Unions.unionAll
SELECT orders.id FROM orders UNION ALL SELECT orders.id FROM orders ORDER BY orders.id ASC LIMIT 3
-- Unions.withLimits
(SELECT orders.id FROM orders LIMIT 1) UNION (SELECT orders.id FROM orders ORDER BY orders.id ASC LIMIT 2)
-- Conditions.always
SELECT orders.id FROM orders WHERE TRUE
-- Conditions.alwaysAnd
SELECT orders.id FROM orders WHERE TRUE AND (orders.id = ?)
-- Conditions.and
SELECT orders.id FROM orders WHERE (orders.id = ?) AND (orders.note = ?)
-- Conditions.andLambda
SELECT orders.id FROM orders WHERE (orders.id = ?) AND (orders.note = ?)
-- Conditions.andMaybe
SELECT orders.id FROM orders WHERE (orders.id = ?) AND (orders.note = ?)
SELECT orders.id FROM orders WHERE orders.id = ?
-- Conditions.andNot
SELECT orders.id FROM orders WHERE (orders.id = ?) AND NOT (orders.note = ?)
-- Conditions.andRight
SELECT orders.id FROM orders WHERE (orders.id = ?) AND (orders.note = ?) AND (orders.is_open = ?)
-- Conditions.andThree
SELECT orders.id FROM orders WHERE (orders.id = ?) AND (orders.note = ?) AND (orders.is_open = ?)
-- Conditions.anyOf
SELECT orders.id FROM orders WHERE orders.id = ANY (SELECT orders.id FROM orders)
-- Conditions.between
SELECT orders.id FROM orders WHERE orders.id BETWEEN ? AND ?
-- Conditions.bool
SELECT orders.id FROM orders WHERE orders.is_open = ?
-- Conditions.boolColumn
SELECT orders.id FROM orders WHERE orders.is_open AND (orders.id = ?)
-- Conditions.boolOnly
SELECT orders.id FROM orders WHERE TRUE AND orders.is_open
-- Conditions.columns
SELECT orders.id FROM orders WHERE orders.id = orders.buyer_id
-- Conditions.compared
SELECT orders.id FROM orders WHERE (orders.id < ?) = (orders.id > ?)
-- Conditions.computed
SELECT orders.id FROM orders WHERE (orders.total * ?) > orders.total
-- Conditions.distinctFrom
SELECT orders.id FROM orders WHERE orders.note IS DISTINCT FROM ?
-- Conditions.enums
SELECT orders.id FROM orders WHERE orders.status = ?
-- Conditions.eq
SELECT orders.id FROM orders WHERE orders.id = ?
-- Conditions.eqMaybe
SELECT orders.id FROM orders WHERE orders.note = ?
SELECT orders.id FROM orders WHERE orders.note IS NULL
-- Conditions.eqNull
SELECT orders.id FROM orders WHERE orders.note IS NULL
-- Conditions.eqQuery
SELECT orders.id FROM orders WHERE orders.id = (SELECT MAX(orders.id) FROM orders)
-- Conditions.exists
SELECT orders.id FROM orders WHERE EXISTS (SELECT order_lines.order_id, order_lines.sku, order_lines.quantity, order_lines.price FROM order_lines WHERE order_lines.order_id = orders.id)
-- Conditions.flag
SELECT stock.sku FROM stock WHERE (stock.amount & ?) = ?
-- Conditions.function
SELECT orders.id FROM orders WHERE LOWER(orders.note) = ?
-- Conditions.greater
SELECT orders.id FROM orders WHERE orders.id > ?
-- Conditions.greaterEq
SELECT orders.id FROM orders WHERE orders.id >= ?
-- Conditions.inKnown
SELECT orders.id FROM orders WHERE orders.status IN (?, ?)
-- Conditions.inList
SELECT orders.id FROM orders WHERE FALSE
SELECT orders.id FROM orders WHERE orders.id = ?
SELECT orders.id FROM orders WHERE orders.id IN (?, ?)
-- Conditions.inNone
SELECT orders.id FROM orders WHERE FALSE
-- Conditions.inOne
SELECT orders.id FROM orders WHERE orders.status = ?
-- Conditions.inQuery
SELECT orders.id FROM orders WHERE orders.buyer_id IN (SELECT customers.id FROM customers WHERE customers.city = ?)
-- Conditions.isNotNull
SELECT orders.id FROM orders WHERE orders.note IS NOT NULL
-- Conditions.isNull
SELECT orders.id FROM orders WHERE orders.note IS NULL
-- Conditions.isNullOrEmpty
SELECT orders.id FROM orders WHERE (orders.note IS NULL) OR (CHAR_LENGTH(orders.note) = ?)
-- Conditions.less
SELECT orders.id FROM orders WHERE orders.id < ?
-- Conditions.lessEq
SELECT orders.id FROM orders WHERE orders.id <= ?
-- Conditions.lessQuery
SELECT orders.id FROM orders WHERE orders.id < (SELECT MAX(orders.id) FROM orders)
-- Conditions.like
SELECT orders.id FROM orders WHERE orders.note LIKE ?
-- Conditions.likeEscaped
SELECT orders.id FROM orders WHERE orders.note LIKE ? ESCAPE ?
-- Conditions.likeLower
SELECT orders.id FROM orders WHERE LOWER(orders.note) LIKE ?
-- Conditions.likeText
SELECT orders.id FROM orders WHERE orders.note LIKE ?
-- Conditions.literal
SELECT orders.id FROM orders WHERE orders.id = 1
-- Conditions.match
SELECT orders.id FROM orders WHERE orders.note LIKE ?
-- Conditions.mixed
SELECT orders.id FROM orders WHERE (orders.id = ?) AND ((orders.note = ?) OR (orders.note IS NULL))
-- Conditions.mixedLeft
SELECT orders.id FROM orders WHERE ((orders.id = ?) OR (orders.id = ?)) AND (orders.note = ?)
-- Conditions.neq
SELECT orders.id FROM orders WHERE orders.id <> ?
-- Conditions.neqMaybe
SELECT orders.id FROM orders WHERE orders.note <> ?
SELECT orders.id FROM orders WHERE orders.note IS NOT NULL
-- Conditions.neqNull
SELECT orders.id FROM orders WHERE orders.note IS NOT NULL
-- Conditions.never
SELECT orders.id FROM orders WHERE FALSE
-- Conditions.not
SELECT orders.id FROM orders WHERE NOT (orders.id = ?)
-- Conditions.notAnd
SELECT orders.id FROM orders WHERE NOT ((orders.id = ?) AND (orders.note = ?))
-- Conditions.notDistinctFrom
SELECT orders.id FROM orders WHERE orders.note IS NOT DISTINCT FROM ?
-- Conditions.notExists
SELECT orders.id FROM orders WHERE NOT EXISTS (SELECT order_lines.sku FROM order_lines WHERE order_lines.order_id = orders.id)
-- Conditions.notInList
SELECT orders.id FROM orders WHERE TRUE
SELECT orders.id FROM orders WHERE orders.id != ?
SELECT orders.id FROM orders WHERE orders.id NOT IN (?, ?)
-- Conditions.notInNone
SELECT orders.id FROM orders WHERE TRUE
-- Conditions.notInQuery
SELECT orders.id FROM orders WHERE orders.buyer_id NOT IN (SELECT customers.id FROM customers)
-- Conditions.notLike
SELECT orders.id FROM orders WHERE orders.note NOT LIKE ?
-- Conditions.ofReference
SELECT orders.id FROM orders WHERE orders.buyer_id = ?
-- Conditions.ofReferenceMaybe
SELECT coupons.code FROM coupons WHERE coupons.owner_id = ?
SELECT coupons.code FROM coupons WHERE coupons.owner_id IS NULL
-- Conditions.or
SELECT orders.id FROM orders WHERE (orders.id = ?) OR (orders.note = ?)
-- Conditions.orLambda
SELECT orders.id FROM orders WHERE (orders.id = ?) OR (orders.note = ?)
-- Conditions.orMaybe
SELECT orders.id FROM orders WHERE (orders.id = ?) OR (orders.note = ?)
SELECT orders.id FROM orders WHERE orders.id = ?
-- Conditions.parameter
SELECT orders.id FROM orders WHERE orders.id = ?
-- Conditions.regexp
SELECT orders.id FROM orders WHERE orders.note ~ ?
-- Conditions.regexpAnyCase
SELECT orders.id FROM orders WHERE orders.note ~* ?
-- Conditions.textLiteral
SELECT orders.id FROM orders WHERE orders.note = 'it''s'
-- Search.adjusted
SELECT orders.id FROM orders WHERE (orders.is_open = ?) AND (orders.status = ?)
SELECT orders.id FROM orders WHERE orders.is_open = ?
-- Search.afterWhere
SELECT orders.id FROM orders WHERE (orders.is_open = ?) AND (orders.status = ?)
SELECT orders.id FROM orders WHERE orders.is_open = ?
-- Search.andWhere
SELECT orders.id FROM orders ORDER BY orders.placed_at DESC LIMIT 10
SELECT orders.id FROM orders WHERE (orders.status = ?) AND (orders.buyer_id = ?) ORDER BY orders.placed_at DESC LIMIT 10
SELECT orders.id FROM orders WHERE orders.buyer_id = ? ORDER BY orders.placed_at DESC LIMIT 10
SELECT orders.id FROM orders WHERE orders.status = ? ORDER BY orders.placed_at DESC LIMIT 10
-- Search.chosen
SELECT orders.id FROM orders WHERE orders.is_open = ?
SELECT orders.id FROM orders WHERE orders.status = ?
-- Search.chosenByWhen
SELECT orders.id FROM orders ORDER BY orders.id ASC
SELECT orders.id FROM orders ORDER BY orders.placed_at ASC
SELECT orders.id FROM orders ORDER BY orders.total DESC
-- Search.chosenIn
SELECT orders.id FROM orders WHERE (orders.status = ?) AND (orders.id > ?)
SELECT orders.id FROM orders WHERE TRUE
-- Search.compound
SELECT orders.id FROM orders
SELECT orders.id FROM orders WHERE (orders.status = ?) AND (orders.note = ?)
SELECT orders.id FROM orders WHERE orders.note = ?
SELECT orders.id FROM orders WHERE orders.status = ?
-- Search.compoundOr
SELECT orders.id FROM orders
SELECT orders.id FROM orders WHERE (orders.status = ?) OR (orders.note = ?)
SELECT orders.id FROM orders WHERE orders.note = ?
SELECT orders.id FROM orders WHERE orders.status = ?
-- Search.counted
SELECT COUNT(*) FROM orders
SELECT COUNT(*) FROM orders WHERE orders.status = ?
SELECT orders.id FROM orders ORDER BY orders.id ASC LIMIT 5
SELECT orders.id FROM orders WHERE orders.status = ? ORDER BY orders.id ASC LIMIT 5
-- Search.extension
SELECT orders.id FROM orders
SELECT orders.id FROM orders WHERE orders.status = ?
-- Search.folded
SELECT orders.id FROM orders WHERE TRUE AND (orders.is_open = ?)
SELECT orders.id FROM orders WHERE TRUE AND (orders.status = ?) AND (orders.is_open = ?)
-- Search.helper
SELECT orders.id FROM orders WHERE (orders.is_open = ?) AND (orders.status = ?)
SELECT orders.id FROM orders WHERE orders.is_open = ?
-- Search.loop
SELECT customers.id FROM customers
SELECT customers.id FROM customers WHERE (customers."name" LIKE ?) AND (customers."name" LIKE ?)
SELECT customers.id FROM customers WHERE customers."name" LIKE ?
-- Search.loopVariable
SELECT customers.id FROM customers WHERE (customers.city = ?) OR (customers."name" = ?)
SELECT customers.id FROM customers WHERE (customers.city = ?) OR (customers."name" = ?) OR (customers."name" = ?)
SELECT customers.id FROM customers WHERE customers.city = ?
-- Search.mapped
SELECT customers.id FROM customers WHERE (customers."name" LIKE ?) OR (customers."name" LIKE ?)
SELECT customers.id FROM customers WHERE customers."name" LIKE ?
-- Search.mixed
SELECT orders.id FROM orders WHERE ((orders.id = ?) OR (orders.id = ?)) AND (orders.status = ?)
SELECT orders.id FROM orders WHERE (orders.id = ?) OR (orders.id = ?)
-- Search.optionalLimit
SELECT orders.id FROM orders
SELECT orders.id FROM orders LIMIT 1
-- Search.optionalOrder
SELECT orders.id FROM orders
SELECT orders.id FROM orders ORDER BY orders.id DESC
-- Search.orWhere
SELECT orders.id FROM orders
SELECT orders.id FROM orders WHERE (orders.status = ?) OR (orders.buyer_id = ?)
SELECT orders.id FROM orders WHERE orders.buyer_id = ?
SELECT orders.id FROM orders WHERE orders.status = ?
-- Search.reduced
SELECT orders.id FROM orders WHERE (orders.is_open = ?) AND (orders.note = ?)
SELECT orders.id FROM orders WHERE (orders.is_open = ?) AND (orders.status = ?)
SELECT orders.id FROM orders WHERE (orders.is_open = ?) AND (orders.status = ?) AND (orders.note = ?)
SELECT orders.id FROM orders WHERE orders.is_open = ?
-- Search.started
SELECT orders.id FROM orders WHERE (orders.is_open = ?) AND (orders.note = ?)
SELECT orders.id FROM orders WHERE (orders.is_open = ?) AND (orders.status = ?)
SELECT orders.id FROM orders WHERE (orders.is_open = ?) AND (orders.status = ?) AND (orders.note = ?)
SELECT orders.id FROM orders WHERE orders.is_open = ?
-- Search.variable
SELECT orders.id FROM orders WHERE TRUE
SELECT orders.id FROM orders WHERE TRUE AND (orders.note LIKE ?)
SELECT orders.id FROM orders WHERE TRUE AND (orders.status = ?)
SELECT orders.id FROM orders WHERE TRUE AND (orders.status = ?) AND (orders.note LIKE ?)
-- Fields.avg
SELECT AVG(orders.total) FROM orders
-- Fields.bits
SELECT (stock.amount & ?), (stock.amount | ?), (stock.amount # ?) FROM stock
-- Fields.case
SELECT CASE WHEN orders.id = ? THEN 'a' ELSE 'b' END FROM orders
-- Fields.caseOf
SELECT CASE stock.amount WHEN ? THEN 'a' ELSE 'b' END FROM stock
-- Fields.caseSum
SELECT SUM(CASE WHEN orders.is_open = ? THEN 1 ELSE 0 END) FROM orders
-- Fields.caseTwo
SELECT CASE WHEN orders.id < ? THEN 1 WHEN orders.id > ? THEN 2 ELSE 0 END FROM orders
-- Fields.cast
SELECT CAST(orders.id AS VARCHAR(10)) FROM orders
-- Fields.castNumber
SELECT CAST(orders.note AS INT) FROM orders
-- Fields.castText
SELECT CAST(orders.id AS TEXT) FROM orders
-- Fields.coalesce
SELECT COALESCE(orders.note, 'a') FROM orders
-- Fields.coalesceThree
SELECT COALESCE(orders.note, orders.note, ?) FROM orders
-- Fields.concat
SELECT CONCAT(orders.note, '-', orders.id) FROM orders
-- Fields.concatWith
SELECT CONCAT_WS(?,orders.note, orders.status) FROM orders
-- Fields.condition
SELECT orders.id > ? FROM orders
-- Fields.count
SELECT COUNT(orders.id) FROM orders
-- Fields.countDistinct
SELECT COUNT(DISTINCT orders.buyer_id) FROM orders
-- Fields.custom
SELECT GREATEST(orders.id, ?) FROM orders
-- Fields.customLong
SELECT FLOOR(orders.total) FROM orders
-- Fields.customText
SELECT REPLACE(orders.note, ?, 'b') FROM orders
-- Fields.date
SELECT CAST(orders.placed_at AS DATE) FROM orders
-- Fields.day
SELECT Extract(DAY FROM orders.placed_at) FROM orders
-- Fields.div
SELECT (orders.total / ?) FROM orders
-- Fields.function
SELECT SOUNDEX(orders.note) FROM orders
-- Fields.groupConcat
SELECT STRING_AGG(orders.note, ?) FROM orders
-- Fields.groupConcatOrdered
SELECT STRING_AGG( DISTINCT orders.note, ? ORDER BY orders.note DESC) FROM orders
-- Fields.hour
SELECT Extract(HOUR FROM orders.placed_at) FROM orders
-- Fields.intSum
SELECT SUM(order_lines.quantity) FROM order_lines
-- Fields.lagOver
SELECT LAG(orders.total, 1) OVER( ORDER BY orders.id ASC) FROM orders
-- Fields.length
SELECT CHAR_LENGTH(orders.note) FROM orders
-- Fields.literals
SELECT TRUE, 5, 'a''b', 1.50 FROM orders
-- Fields.locate
SELECT POSITION(? IN orders.note) FROM orders
-- Fields.lower
SELECT LOWER(orders.note) FROM orders
-- Fields.max
SELECT MAX(orders.id) FROM orders
-- Fields.min
SELECT MIN(orders.placed_at) FROM orders
-- Fields.minus
SELECT (orders.total - ?) FROM orders
-- Fields.mod
SELECT (stock.amount % ?) FROM stock
-- Fields.month
SELECT Extract(MONTH FROM orders.placed_at) FROM orders
-- Fields.nested
SELECT ((stock.amount + ?) * ?) FROM stock
-- Fields.nestedSum
SELECT SUM((order_lines.price * order_lines.price)) FROM order_lines
-- Fields.now
SELECT CURRENT_TIMESTAMP FROM orders
-- Fields.nullValue
SELECT NULL FROM orders
-- Fields.operator
SELECT (stock.amount << ?) FROM stock
-- Fields.ownFunction
SELECT GREATEST(orders.id, orders.buyer_id) FROM orders
-- Fields.plus
SELECT (orders.total + ?) FROM orders
-- Fields.plusColumn
SELECT (orders.total + orders.total) FROM orders
-- Fields.query
SELECT (SELECT SUM(order_lines.quantity) FROM order_lines WHERE order_lines.order_id = orders.id) FROM orders
-- Fields.queryAliased
SELECT (SELECT SUM(order_lines.quantity) FROM order_lines WHERE order_lines.order_id = orders.id) amount FROM orders
-- Fields.random
SELECT orders.id FROM orders ORDER BY RANDOM() ASC LIMIT 1
-- Fields.rankOrdered
SELECT RANK() OVER( ORDER BY orders.total ASC) FROM orders
-- Fields.rem
SELECT (stock.amount % ?) FROM stock
-- Fields.rowNumber
SELECT ROW_NUMBER() OVER(PARTITION BY orders.buyer_id ORDER BY orders.placed_at DESC) FROM orders
-- Fields.rowNumberAll
SELECT ROW_NUMBER() OVER() FROM orders
-- Fields.rows
SELECT SUM(orders.total) OVER( ORDER BY orders.id ASC ROWS BETWEEN UNBOUNDED PRECEDING AND CURRENT ROW) FROM orders
-- Fields.stdDev
SELECT STDDEV_POP(orders.total) FROM orders
-- Fields.substring
SELECT SUBSTRING(orders.note, 1, 3) FROM orders
-- Fields.sum
SELECT SUM(orders.total) FROM orders
-- Fields.sumOver
SELECT SUM(orders.total) OVER(PARTITION BY orders.buyer_id) FROM orders
-- Fields.textPlus
SELECT CONCAT(customers."name", ?::text) FROM customers
-- Fields.textPlusColumn
SELECT CONCAT(customers."name", customers."name") FROM customers
-- Fields.times
SELECT (orders.total * orders.total) FROM orders
-- Fields.timestamp
SELECT CURRENT_TIMESTAMP FROM orders
-- Fields.today
SELECT CURRENT_DATE FROM orders
-- Fields.trim
SELECT TRIM(orders.note) FROM orders
-- Fields.upper
SELECT UPPER(orders.note) FROM orders
-- Fields.variance
SELECT VAR_SAMP(orders.total) FROM orders
-- Fields.year
SELECT Extract(YEAR FROM orders.placed_at) FROM orders
-- Writes.batch
INSERT INTO stock (sku, amount) VALUES (?, ?)
-- Writes.batchDefaults
INSERT INTO coupons ("label", code, percent) VALUES (?, ?, ?)
-- Writes.batchFixed
INSERT INTO stock (sku, amount) VALUES (?, ?)
-- Writes.batchIgnore
INSERT INTO stock (sku, amount) VALUES (?, ?) ON CONFLICT DO NOTHING
-- Writes.batchManyRows
INSERT INTO stock (sku, amount) VALUES (?, ?)
INSERT INTO stock (sku, amount) VALUES (?, ?), (?, ?)
-- Writes.batchNamed
INSERT INTO stock (sku, amount, shelf) VALUES (?, ?, ?)
-- Writes.batchUpsert
INSERT INTO stock (sku, amount) VALUES (?, ?) ON CONFLICT (sku) DO UPDATE SET amount=EXCLUDED.amount
-- Writes.delete
DELETE FROM orders WHERE orders.id = ?
-- Writes.deleteAll
DELETE FROM orders
-- Writes.deleteJoin
DELETE FROM order_lines USING orders WHERE orders.id = order_lines.order_id AND orders.is_open = ?
-- Writes.deleteMany
DELETE FROM orders WHERE FALSE
DELETE FROM orders WHERE orders.id = ?
DELETE FROM orders WHERE orders.id IN (?, ?)
-- Writes.deleteReturning
DELETE FROM orders WHERE orders.id = ? RETURNING orders.note
-- Writes.deleteThis
DELETE FROM orders WHERE orders.id = ?
-- Writes.eachInLoop
INSERT INTO customers ("name") VALUES (?)
-- Writes.either
INSERT INTO customers ("name") VALUES (?)
UPDATE customers SET "name"=? WHERE customers.id = ?
-- Writes.findOrInsert
INSERT INTO customers ("name") VALUES (?)
SELECT customers.id FROM customers WHERE customers."name" = ?
-- Writes.insert
INSERT INTO customers ("name", email) VALUES (?, ?)
-- Writes.insertClientDefault
INSERT INTO coupons (code, percent, "label") VALUES (?, ?, ?)
-- Writes.insertClientDefaultGiven
INSERT INTO coupons (code, "label", percent, owner_id) VALUES (?, ?, ?, ?)
-- Writes.insertDefaults
INSERT INTO "user" DEFAULT VALUES
-- Writes.insertExpression
INSERT INTO stock (sku, amount) VALUES (?, (SELECT MAX(stock.amount) FROM stock))
-- Writes.insertGet
INSERT INTO customers ("name") VALUES (?)
-- Writes.insertGetInfix
INSERT INTO customers ("name") VALUES (?)
-- Writes.insertId
INSERT INTO customers ("name") VALUES (?)
-- Writes.insertIgnore
INSERT INTO stock (sku, amount) VALUES (?, ?) ON CONFLICT DO NOTHING
-- Writes.insertIgnoreId
INSERT INTO customers ("name") VALUES (?) ON CONFLICT DO NOTHING
-- Writes.insertNothing
INSERT INTO tags DEFAULT VALUES
-- Writes.insertQuery
INSERT INTO stock (sku, amount, shelf) SELECT order_lines.sku, order_lines.quantity, order_lines.quantity FROM order_lines
-- Writes.insertQueryColumns
INSERT INTO stock (sku, amount) SELECT order_lines.sku, order_lines.quantity FROM order_lines
-- Writes.insertQueryIgnore
INSERT INTO stock (sku, amount) SELECT order_lines.sku, order_lines.quantity FROM order_lines ON CONFLICT DO NOTHING
-- Writes.insertReturning
INSERT INTO customers ("name") VALUES (?) RETURNING customers.id
-- Writes.insertReturningAll
INSERT INTO customers ("name") VALUES (?) RETURNING customers.id, customers."name", customers.email, customers.city
-- Writes.insertSequence
INSERT INTO receipts (receipt_id, order_id, "number") VALUES (?, ?, NEXTVAL('receipt_numbers'))
-- Writes.insertSome
INSERT INTO orders (buyer_id, total) VALUES (?, ?)
INSERT INTO orders (buyer_id, total, note) VALUES (?, ?, ?)
-- Writes.insertThis
INSERT INTO customers ("name", city) VALUES (?, ?)
-- Writes.insertWithDefaults
INSERT INTO orders (buyer_id, total) VALUES (?, ?)
-- Writes.mapped
INSERT INTO stock (sku, amount) VALUES (?, ?)
-- Writes.ofObject
INSERT INTO stock (sku, amount) VALUES (?, ?)
-- Writes.update
UPDATE orders SET note=? WHERE orders.id = ?
-- Writes.updateAll
UPDATE orders SET is_open=?
-- Writes.updateExpression
UPDATE stock SET amount=(stock.amount - ?) WHERE stock.sku = ?
-- Writes.updateFromColumn
UPDATE stock SET shelf=stock.amount
-- Writes.updateJoin
UPDATE orders SET note=? FROM customers WHERE customers.id = orders.buyer_id AND customers.city = ?
-- Writes.updateJoinTwo
UPDATE orders SET note=customers."name", is_open=? FROM customers WHERE orders.buyer_id = customers.id AND customers.city = ?
-- Writes.updateLambda
UPDATE stock SET amount=(stock.amount + ?) WHERE stock.sku = ?
-- Writes.updateQuery
UPDATE orders SET total=(SELECT SUM(order_lines.price) FROM order_lines WHERE order_lines.order_id = orders.id) WHERE orders.id = ?
-- Writes.updateReturning
UPDATE orders SET note=? WHERE orders.id = ? RETURNING orders.id, orders.note
-- Writes.updateSome
UPDATE orders SET is_open=? WHERE orders.id = ?
UPDATE orders SET is_open=?, note=? WHERE orders.id = ?
UPDATE orders SET is_open=?, note=?, status=? WHERE orders.id = ?
UPDATE orders SET is_open=?, status=? WHERE orders.id = ?
-- Writes.updateTwice
UPDATE orders SET note=?, status=? WHERE orders.id = ?
-- Writes.updateTwo
UPDATE orders SET note=?, status=? WHERE orders.id = ?
-- Writes.updateWhere
UPDATE orders SET status=? WHERE (orders.id = ?) AND (orders.is_open = ?)
-- Writes.upsert
INSERT INTO stock (sku, amount) VALUES (?, ?) ON CONFLICT (sku) DO UPDATE SET amount=EXCLUDED.amount
-- Writes.upsertExclude
INSERT INTO stock (sku, amount, shelf) VALUES (?, ?, ?) ON CONFLICT (sku) DO UPDATE SET amount=EXCLUDED.amount
-- Writes.upsertInsertValue
INSERT INTO stock (sku, amount) VALUES (?, ?) ON CONFLICT (sku) DO UPDATE SET amount=(stock.amount + EXCLUDED.amount)
-- Writes.upsertKey
INSERT INTO countries (iso, title) VALUES (?, ?) ON CONFLICT (title) DO UPDATE SET iso=EXCLUDED.iso
-- Writes.upsertOnlyKey
INSERT INTO stock (sku) VALUES (?) ON CONFLICT (sku) DO UPDATE SET sku=EXCLUDED.sku
-- Writes.upsertReturning
INSERT INTO stock (sku, amount) VALUES (?, ?) ON CONFLICT (sku) DO UPDATE SET amount=EXCLUDED.amount RETURNING stock.sku, stock.amount, stock.shelf
-- Writes.upsertUnique
INSERT INTO countries (iso, title) VALUES (?, ?) ON CONFLICT (iso) DO UPDATE SET title=EXCLUDED.title
-- Writes.upsertUpdate
INSERT INTO stock (sku, amount) VALUES (?, ?) ON CONFLICT (sku) DO UPDATE SET amount=(stock.amount + ?)
-- Writes.upsertWhere
INSERT INTO stock (sku, amount) VALUES (?, ?) ON CONFLICT (sku) DO UPDATE SET amount=EXCLUDED.amount WHERE stock.amount < ?
-- NamesOf.aliased
SELECT NamesTable."userName" FROM depot.boxes NamesTable
-- NamesOf.aliasedField
SELECT depot.boxes."order" userId FROM depot.boxes
-- NamesOf.aliasedKeyword
SELECT "table"."order" FROM depot.boxes "table"
-- NamesOf.all
SELECT depot.boxes."order", depot.boxes."userName", depot.boxes.upper_id, depot.boxes."comment", depot.boxes."version", depot.boxes."limit", depot.boxes."first-one" FROM depot.boxes
-- NamesOf.byObject
SELECT reviews.id, reviews."text", reviews.stars, reviews.order_id, reviews.parent_id FROM reviews WHERE reviews.id = ?
-- NamesOf.byObjectInsert
INSERT INTO reviews ("text", stars) VALUES (?, ?)
-- NamesOf.compositeId
SELECT shelves.hall, shelves.place, shelves."label" FROM shelves WHERE (shelves.place = ?) AND (shelves.hall = ?)
-- NamesOf.insert
INSERT INTO depot.boxes ("order", "userName", upper_id, "comment", "version", "limit", "first-one") VALUES (?, ?, ?, ?, ?, ?, ?)
-- NamesOf.mixedCase
SELECT boxlabels.id, boxlabels."labelText" FROM boxlabels WHERE boxlabels."labelText" = ?
-- NamesOf.mixedCaseUpdate
UPDATE boxlabels SET "labelText"=? WHERE boxlabels.id = ?
-- NamesOf.ofEntityId
SELECT orders.id FROM orders WHERE orders.buyer_id = ?
-- NamesOf.reserved
SELECT "user".id, "user"."group" FROM "user" WHERE "user"."group" = ?
-- NamesOf.reservedDelete
DELETE FROM "user" WHERE "user"."group" = ?
-- NamesOf.reservedInsert
INSERT INTO "user" ("group") VALUES (?)
-- NamesOf.textId
SELECT countries.iso, countries.title FROM countries WHERE countries.iso = ?
-- NamesOf.textIdInsert
INSERT INTO countries (iso, title) VALUES (?, ?)
-- NamesOf.twoIds
SELECT shelves.hall, shelves.place, shelves."label" FROM shelves WHERE shelves.hall = ?
-- NamesOf.update
UPDATE depot.boxes SET upper_id=?, "limit"=? WHERE depot.boxes."userName" = ?
-- Flows.countDecides
INSERT INTO orders (buyer_id, total) VALUES (?, ?)
UPDATE orders SET is_open=? WHERE orders.id = ?
-- Flows.early
DELETE FROM orders WHERE orders.id = ?
-- Flows.exec
SELECT 1
-- Flows.execArgs
DELETE FROM orders WHERE id = ?
-- Flows.execArgsAndType
SELECT note FROM orders WHERE id = ?
-- Flows.execEmpty
-- Flows.execManager
DELETE FROM orders
-- Flows.execMany
DELETE FROM customers
DELETE FROM orders
-- Flows.execMargin
SELECT id FROM orders
-- Flows.execMarginOf
DELETE FROM customers WHERE id = 1 | 2
DELETE FROM orders WHERE id = 1 | 2
-- Flows.execText
ANALYZE customers
ANALYZE orders
-- Flows.execTrimmed
SELECT id FROM orders
-- Flows.execUpdate
UPDATE orders SET note = NULL
-- Flows.leaves
DELETE FROM orders WHERE orders.id = ?
-- Flows.nested
SELECT orders.is_open FROM orders WHERE orders.id = ?
UPDATE orders SET is_open=? WHERE orders.id = ?
-- Flows.outside
SELECT orders.id FROM orders WHERE orders.id = ?
-- Flows.resultDecides
DELETE FROM orders WHERE orders.id = ?
SELECT orders.status FROM orders WHERE orders.id = ?
-- Flows.rowsInLoop
SELECT order_lines.order_id, order_lines.sku, order_lines.quantity, order_lines.price FROM order_lines WHERE order_lines.order_id = ?
SELECT orders.id FROM orders
-- Flows.suspended
SELECT orders.id FROM orders WHERE orders.id = ?
-- Flows.twoResults
INSERT INTO customers ("name") VALUES (?)
SELECT customers.id FROM customers WHERE customers."name" = ?
-- Flows.wrapped
SELECT orders.id FROM orders WHERE orders.id = ?
-- Shapes.also
SELECT COUNT(*) FROM orders WHERE orders.id = ?
SELECT orders.note FROM orders WHERE orders.id = ?
-- Shapes.applied
SELECT orders.id FROM orders LIMIT 3
SELECT orders.id FROM orders WHERE orders.id = ?
-- Shapes.caught
DELETE FROM orders WHERE orders.id = ?
SELECT reviews.id FROM reviews
-- Shapes.changedInRounds
SELECT orders.id FROM orders ORDER BY orders.id ASC LIMIT 1
SELECT orders.id FROM orders ORDER BY orders.id ASC LIMIT 1 OFFSET 1
SELECT orders.id FROM orders ORDER BY orders.id ASC LIMIT 1 OFFSET 2
-- Shapes.classes
SELECT orders.id FROM orders WHERE (orders.id = ?) AND (orders.is_open = ?)
-- Shapes.compoundEmpty
SELECT customers.id FROM customers WHERE customers.city = ?
-- Shapes.computeIfAbsent
INSERT INTO customers ("name") VALUES (?)
-- Shapes.conditionAsArgument
SELECT orders.id FROM orders WHERE orders.id = ?
-- Shapes.conditionFromLoop
SELECT customers.id FROM customers WHERE (customers."name" = ?) OR (customers."name" = ?)
SELECT customers.id FROM customers WHERE customers."name" = ?
-- Shapes.differentRounds
SELECT customers.id FROM customers
SELECT customers.id FROM customers WHERE (customers."name" = ?) OR (customers.email = ?)
SELECT customers.id FROM customers WHERE customers."name" = ?
-- Shapes.early
DELETE FROM customers WHERE customers."name" = ?
DELETE FROM customers WHERE customers."name" IN (?, ?)
-- Shapes.elvis
INSERT INTO customers ("name") VALUES (?)
SELECT customers.id FROM customers WHERE customers."name" = ?
-- Shapes.entries
UPDATE stock SET amount=? WHERE stock.sku = ?
-- Shapes.exists
SELECT orders.id FROM orders WHERE orders.id = ? LIMIT 1
-- Shapes.explained
EXPLAIN SELECT orders.id FROM orders WHERE orders.id = ?
-- Shapes.fails
INSERT INTO customers ("name") VALUES (?)
-- Shapes.forEachOfMap
DELETE FROM customers WHERE customers."name" = ?
-- Shapes.functionFromOutside
SELECT orders.id FROM orders WHERE orders.id = ?
-- Shapes.getOrPut
SELECT customers.id FROM customers WHERE customers."name" = ?
-- Shapes.helperTwice
DELETE FROM tags
SELECT orders.id FROM orders WHERE (orders.id = ?) AND (orders.is_open = ?)
-- Shapes.ifEmpty
SELECT customers.id FROM customers
SELECT customers.id FROM customers WHERE customers."name" = ?
-- Shapes.listOfConditions
SELECT customers.id FROM customers
SELECT customers.id FROM customers WHERE (customers."name" <> ?) AND (customers."name" <> ?)
SELECT customers.id FROM customers WHERE (customers.city = ?) AND (customers."name" <> ?)
SELECT customers.id FROM customers WHERE (customers.city = ?) AND (customers."name" <> ?) AND (customers."name" <> ?)
SELECT customers.id FROM customers WHERE customers."name" <> ?
SELECT customers.id FROM customers WHERE customers.city = ?
-- Shapes.nothingToSet
UPDATE orders SET note=? WHERE orders.id = ?
-- Shapes.operatorOfConditions
SELECT orders.id FROM orders WHERE (orders.id = ?) ~ orders.note
-- Shapes.ownFunction
SELECT STARS(reviews.stars) FROM reviews
-- Shapes.ownInsert
INSERT INTO "User" ("name") VALUES (?)
-- Shapes.ownNames
SELECT "User".id, "User"."name" FROM "User" WHERE "User"."name" = ?
-- Shapes.ownOperator
SELECT orders.id FROM orders WHERE (orders.note ~ ?) AND (orders.is_open = ?)
-- Shapes.ownUpdate
UPDATE "User" SET "name"=? WHERE "User".id = ?
-- Shapes.plainKeys
SELECT visits.id FROM visits INNER JOIN "User" ON "User".id = visits.user_id
-- Shapes.plainKeysBack
SELECT "User".id FROM "User" LEFT JOIN visits ON "User".id = visits.user_id
-- Shapes.queryFromLoop
SELECT customers.id FROM customers WHERE customers."name" = ?
-- Shapes.runCatching
DELETE FROM orders WHERE orders.id = ?
-- Shapes.scoped
DELETE FROM orders WHERE orders.id = ?
DELETE FROM tags
-- Shapes.twiceInRound
SELECT customers.id FROM customers WHERE (customers.city = ?) OR (customers."name" = ?) OR (customers.email = ?)
SELECT customers.id FROM customers WHERE (customers.city = ?) OR (customers."name" = ?) OR (customers.email = ?) OR (customers."name" = ?) OR (customers.email = ?)
SELECT customers.id FROM customers WHERE customers.city = ?
-- Shapes.wholeNames
SELECT orders.id FROM orders WHERE (orders.id = ?) OR (orders.id = ?)
-- Entities.all
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders
-- Entities.allCount
SELECT COUNT(*) FROM orders
-- Entities.change
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=? WHERE id = ?
-- Entities.changeAll
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.is_open = ?
UPDATE orders SET note=? WHERE id = ?
-- Entities.changeAndFlush
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=? WHERE orders.id = ?
-- Entities.changeByMethod
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.id = ?
UPDATE orders SET is_open=? WHERE id = ?
-- Entities.changeReference
SELECT customers.id, customers."name", customers.email, customers.city FROM customers WHERE customers.id = ?
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.id = ?
UPDATE orders SET buyer_id=? WHERE id = ?
-- Entities.changeSome
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.id = ?
UPDATE orders SET is_open=? WHERE id = ?
UPDATE orders SET is_open=?, note=? WHERE id = ?
UPDATE orders SET note=? WHERE id = ?
-- Entities.changeThenRead
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.id = ?
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.is_open = ?
UPDATE orders SET note=? WHERE id = ?
-- Entities.changeTwo
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.id = ?
UPDATE orders SET is_open=?, note=? WHERE id = ?
-- Entities.count
SELECT COUNT(orders.id) FROM orders
-- Entities.countSome
SELECT COUNT(orders.id) FROM orders WHERE orders.is_open = ?
-- Entities.delete
DELETE FROM orders WHERE orders.id = ?
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.id = ?
-- Entities.deleteAll
DELETE FROM orders WHERE orders.id = ?
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.is_open = ?
-- Entities.deleteNew
-- Entities.dslAndDao
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.id = ?
UPDATE customers SET city=? WHERE customers.id = ?
UPDATE orders SET note=? WHERE id = ?
-- Entities.find
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.status = ?
-- Entities.findById
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.id = ?
-- Entities.findByIdAndUpdate
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.id = ? FOR UPDATE
UPDATE orders SET note=? WHERE id = ?
-- Entities.findCount
SELECT COUNT(*) FROM orders WHERE orders.is_open = ?
-- Entities.findEmpty
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.is_open = ? LIMIT 1
-- Entities.findFirst
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.is_open = ?
-- Entities.findLocked
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.is_open = ? FOR UPDATE
-- Entities.findOp
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.is_open = ?
-- Entities.findOrdered
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.is_open = ? ORDER BY orders.placed_at DESC LIMIT 5
-- Entities.findPage
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders LIMIT 5 OFFSET 10
-- Entities.forIds
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.id = ?
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.id IN (?, ?)
-- Entities.get-IoAF18A
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.id = ?
-- Entities.load
SELECT customers.id, customers."name", customers.email, customers.city FROM customers WHERE customers.id = ?
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.id = ?
-- Entities.new
INSERT INTO customers ("name") VALUES (?)
-- Entities.newAfterFlush
INSERT INTO customers ("name") VALUES (?)
INSERT INTO customers ("name", city) VALUES (?, ?)
SELECT customers.id, customers."name", customers.email, customers.city FROM customers WHERE customers."name" = ? LIMIT 1
UPDATE customers SET city=? WHERE id = ?
-- Entities.newAfterQuery
INSERT INTO customers ("name", city, email) VALUES (?, ?, ?)
INSERT INTO customers ("name", email) VALUES (?, ?)
SELECT customers.id, customers."name", customers.email, customers.city FROM customers WHERE customers."name" = ? LIMIT 1
-- Entities.newSome
INSERT INTO customers ("name") VALUES (?)
INSERT INTO customers ("name", email) VALUES (?, ?)
-- Entities.newText
INSERT INTO countries (iso, title) VALUES (?, ?)
-- Entities.newThree
INSERT INTO tags ("label") VALUES (?)
-- Entities.newTwo
INSERT INTO customers ("name", city) VALUES (?, ?)
INSERT INTO customers ("name", email, city) VALUES (?, ?, ?)
-- Entities.newUuid
INSERT INTO coupons (code, "label", percent) VALUES (?, ?, ?)
-- Entities.newWithDefaults
INSERT INTO customers ("name") VALUES (?)
INSERT INTO orders (buyer_id, total, status, is_open) VALUES (?, ?, ?, ?)
-- Entities.newWithId
INSERT INTO customers (id, "name") VALUES (?, ?)
-- Entities.optionalReference
SELECT coupons.code, coupons."label", coupons.percent, coupons.owner_id, coupons."day" FROM coupons WHERE coupons.code = ?
SELECT customers.id, customers."name", customers.email, customers.city FROM customers WHERE customers.id = ?
-- Entities.optionalReferrers
SELECT coupons.code, coupons."label", coupons.percent, coupons.owner_id, coupons."day" FROM coupons WHERE coupons.owner_id = ?
SELECT customers.id, customers."name", customers.email, customers.city FROM customers WHERE customers.id = ?
-- Entities.reference
SELECT customers.id, customers."name", customers.email, customers.city FROM customers WHERE customers.id = ?
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.id = ?
-- Entities.referenceId
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.id = ?
-- Entities.referenceInLoop
SELECT customers.id, customers."name", customers.email, customers.city FROM customers WHERE customers.id = ?
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders
-- Entities.referrers
SELECT customers.id, customers."name", customers.email, customers.city FROM customers WHERE customers.id = ?
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.buyer_id = ?
-- Entities.referrersCount
SELECT COUNT(*) FROM orders WHERE orders.buyer_id = ?
SELECT customers.id, customers."name", customers.email, customers.city FROM customers WHERE customers.id = ?
-- Entities.referrersInLoop
SELECT customers.id, customers."name", customers.email, customers.city FROM customers
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.buyer_id = ?
-- Entities.referrersOrdered
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.id = ?
SELECT reviews.id, reviews."text", reviews.stars, reviews.order_id, reviews.parent_id FROM reviews WHERE reviews.order_id = ? ORDER BY reviews.stars ASC
-- Entities.refresh
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.id = ?
-- Entities.setVia
DELETE FROM order_tags WHERE (order_tags.order_id = ?) AND (order_tags.tag_id != ?)
INSERT INTO order_tags (order_id, tag_id) VALUES (?, ?)
INSERT INTO tags ("label") VALUES (?)
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.id = ?
SELECT tags.id, tags."label", order_tags.tag_id, order_tags.order_id FROM tags INNER JOIN order_tags ON tags.id = order_tags.tag_id WHERE order_tags.order_id = ?
-- Entities.textId
SELECT countries.iso, countries.title FROM countries WHERE countries.iso = ?
-- Entities.via
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.id = ?
SELECT tags.id, tags."label", order_tags.tag_id, order_tags.order_id FROM tags INNER JOIN order_tags ON tags.id = order_tags.tag_id WHERE order_tags.order_id = ?
-- Entities.with
SELECT customers.id, customers."name", customers.email, customers.city FROM customers WHERE customers.id = ?
SELECT customers.id, customers."name", customers.email, customers.city FROM customers WHERE customers.id IN (?, ?)
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders
-- Entities.withMany
SELECT customers.id, customers."name", customers.email, customers.city FROM customers
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.buyer_id = ?
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.buyer_id IN (?, ?)
-- Entities.withNested
SELECT customers.id, customers."name", customers.email, customers.city FROM customers
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.buyer_id = ?
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders WHERE orders.buyer_id IN (?, ?)
SELECT tags.id, tags."label", order_tags.order_id, order_tags.tag_id FROM tags INNER JOIN order_tags ON order_tags.tag_id = tags.id WHERE order_tags.order_id = ?
SELECT tags.id, tags."label", order_tags.order_id, order_tags.tag_id FROM tags INNER JOIN order_tags ON order_tags.tag_id = tags.id WHERE order_tags.order_id IN (?, ?)
-- Entities.withTwo
SELECT customers.id, customers."name", customers.email, customers.city FROM customers WHERE customers.id = ?
SELECT customers.id, customers."name", customers.email, customers.city FROM customers WHERE customers.id IN (?, ?)
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders
SELECT reviews.id, reviews."text", reviews.stars, reviews.order_id, reviews.parent_id FROM reviews WHERE reviews.order_id = ? ORDER BY reviews.stars ASC
SELECT reviews.id, reviews."text", reviews.stars, reviews.order_id, reviews.parent_id FROM reviews WHERE reviews.order_id IN (?, ?) ORDER BY reviews.stars ASC
-- Entities.withVia
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders
SELECT tags.id, tags."label", order_tags.order_id, order_tags.tag_id FROM tags INNER JOIN order_tags ON order_tags.tag_id = tags.id WHERE order_tags.order_id = ?
SELECT tags.id, tags."label", order_tags.order_id, order_tags.tag_id FROM tags INNER JOIN order_tags ON order_tags.tag_id = tags.id WHERE order_tags.order_id IN (?, ?)
-- Entities.wrapRows
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at, customers.id, customers."name", customers.email, customers.city FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE customers.city = ?
-- Entities.wrapRowsSelected
SELECT orders.id, orders.status, orders.note, orders.buyer_id, orders.total, orders.is_open, orders.placed_at FROM orders INNER JOIN customers ON customers.id = orders.buyer_id
