-- selects.aggregates
SELECT sum(order_lines.unit_price) AS sum_1, avg(order_lines.unit_price) AS avg_1, min(order_lines.unit_price) AS min_1, max(order_lines.unit_price) AS max_1 FROM order_lines WHERE order_lines.order_id = ?
-- selects.always_true
SELECT orders.id FROM orders WHERE orders.status = ?
SELECT orders.id FROM orders WHERE true = 1
-- selects.and_or
SELECT orders.id FROM orders WHERE (orders.id = ? OR orders.id = ? AND orders.note IS NULL) AND (orders.id = ? OR orders.id = ? AND orders.id = ?) AND NOT (orders.id = ? OR orders.id = ?)
-- selects.any_and_has
SELECT orders.id FROM orders WHERE (EXISTS (SELECT 1 FROM order_lines WHERE orders.id = order_lines.order_id AND order_lines.sku = ?)) AND (EXISTS (SELECT 1 FROM customers WHERE customers.id = orders.buyer_id AND customers.active = 1)) AND (EXISTS (SELECT 1 FROM customers WHERE customers.id = orders.buyer_id AND customers.full_name = ?)) AND NOT (EXISTS (SELECT 1 FROM tags, order_tags WHERE orders.id = order_tags.order_id AND tags.id = order_tags.tag_id))
-- selects.any_word
SELECT customers.id FROM customers
SELECT customers.id FROM customers WHERE lower(customers.full_name) LIKE lower(?)
SELECT customers.id FROM customers WHERE lower(customers.full_name) LIKE lower(?) OR lower(customers.full_name) LIKE lower(?)
-- selects.arithmetic
SELECT order_lines.quantity + ? AS anon_1, order_lines.quantity - ? AS anon_2, order_lines.quantity * ? AS anon_3, order_lines.quantity / ? AS anon_4, FLOOR(order_lines.quantity / ?) AS anon_5 FROM order_lines WHERE order_lines.quantity % ? = ? AND -order_lines.quantity < ?
-- selects.between
SELECT orders.id FROM orders WHERE orders.placed_at BETWEEN ? AND ? AND date(orders.placed_at) = ?
-- selects.booleans
SELECT customers.id FROM customers WHERE customers.active = 1 AND customers.active = 0 AND customers.active = 0 AND customers.active = true AND customers.active IS true AND customers.active IS false
-- selects.by_field_names
SELECT orders.id FROM orders
SELECT orders.id FROM orders WHERE orders.note = ?
SELECT orders.id FROM orders WHERE orders.status = ?
SELECT orders.id FROM orders WHERE orders.status = ? AND orders.note = ?
-- selects.by_primary_key
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- selects.cases
SELECT CASE WHEN (orders.total > ?) THEN ? WHEN (orders.total > ?) THEN ? ELSE ? END AS anon_1, sum(CASE WHEN (orders.status = ?) THEN ? ELSE ? END) AS sum_1 FROM orders GROUP BY CASE WHEN (orders.total > ?) THEN ? WHEN (orders.total > ?) THEN ? ELSE ? END
-- selects.casts
SELECT CAST(orders.total AS SIGNED INTEGER) AS total, CAST(orders.id AS CHAR) AS id, ? AS anon_1 FROM orders
-- selects.columns
SELECT orders.id, customers.full_name FROM orders INNER JOIN customers ON customers.id = orders.buyer_id
-- selects.common_table
WITH big AS (SELECT orders.buyer_id AS buyer_id, orders.total AS total FROM orders WHERE orders.total > ?) SELECT customers.full_name, big.total FROM customers INNER JOIN big ON big.buyer_id = customers.id
-- selects.comparisons
SELECT orders.id FROM orders WHERE orders.id != ? AND orders.id > ? AND orders.id >= ? AND orders.id < ? AND orders.id <= ?
-- selects.concat
SELECT concat(customers.full_name, ?, customers.email) AS anon_1 FROM customers
-- selects.count_column
SELECT count(orders.id) AS count_1, count(DISTINCT orders.buyer_id) AS count_2 FROM orders
-- selects.count_rows
SELECT count(*) AS count_1 FROM orders
-- selects.distinct
SELECT DISTINCT orders.buyer_id FROM orders
-- selects.dynamic_relationship
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT reviews.id AS reviews_id, reviews.order_id AS reviews_order_id, reviews.answer_to_id AS reviews_answer_to_id, reviews.stars AS reviews_stars, reviews.text AS reviews_text, reviews.hidden AS reviews_hidden, reviews.deleted_at AS reviews_deleted_at FROM reviews WHERE ? = reviews.order_id AND reviews.hidden IS false AND reviews.stars >= ? ORDER BY reviews.id
SELECT reviews.id AS reviews_id, reviews.order_id AS reviews_order_id, reviews.answer_to_id AS reviews_answer_to_id, reviews.stars AS reviews_stars, reviews.text AS reviews_text, reviews.hidden AS reviews_hidden, reviews.deleted_at AS reviews_deleted_at FROM reviews WHERE ? = reviews.order_id AND reviews.hidden IS false ORDER BY reviews.id
-- selects.eager_by_mapping
SELECT profiles.customer_id, profiles.motto, customers_1.id, customers_1.full_name, customers_1.email, customers_1.active, customers_1.created_at, customers_1.updated_at FROM profiles LEFT OUTER JOIN customers AS customers_1 ON customers_1.id = profiles.customer_id
-- selects.eager_contains
SELECT customers.id, customers.full_name, customers.email, customers.active, customers.created_at, customers.updated_at, orders.id AS id_1, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at AS created_at_1, orders.updated_at AS updated_at_1 FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE customers.active = 1
-- selects.eager_joined
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at, customers_1.id AS id_1, customers_1.full_name, customers_1.email, customers_1.active, customers_1.created_at AS created_at_1, customers_1.updated_at AS updated_at_1 FROM orders LEFT OUTER JOIN customers AS customers_1 ON customers_1.id = orders.buyer_id
-- selects.eager_joined_inner
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at, customers_1.id AS id_1, customers_1.full_name, customers_1.email, customers_1.active, customers_1.created_at AS created_at_1, customers_1.updated_at AS updated_at_1, order_lines_1.id AS id_2, order_lines_1.order_id, order_lines_1.sku, order_lines_1.quantity, order_lines_1.unit_price FROM orders INNER JOIN customers AS customers_1 ON customers_1.id = orders.buyer_id LEFT OUTER JOIN order_lines AS order_lines_1 ON orders.id = order_lines_1.order_id ORDER BY order_lines_1.id
-- selects.eager_joined_limit
SELECT anon_1.id, anon_1.buyer_id, anon_1.status, anon_1.total, anon_1.note, anon_1.placed_at, anon_1.created_at, anon_1.updated_at, order_lines_1.id AS id_1, order_lines_1.order_id, order_lines_1.sku, order_lines_1.quantity, order_lines_1.unit_price FROM (SELECT orders.id AS id, orders.buyer_id AS buyer_id, orders.status AS status, orders.total AS total, orders.note AS note, orders.placed_at AS placed_at, orders.created_at AS created_at, orders.updated_at AS updated_at FROM orders ORDER BY orders.id LIMIT ?) AS anon_1 LEFT OUTER JOIN order_lines AS order_lines_1 ON anon_1.id = order_lines_1.order_id ORDER BY anon_1.id, order_lines_1.id
-- selects.eager_nested
SELECT customers.id, customers.full_name, customers.email, customers.active, customers.created_at, customers.updated_at FROM customers
SELECT order_lines.order_id AS order_lines_order_id, order_lines.id AS order_lines_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.order_id IN (?) ORDER BY order_lines.id
SELECT orders.buyer_id AS orders_buyer_id, orders.id AS orders_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.buyer_id IN (?)
-- selects.eager_selectin
SELECT customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at FROM customers WHERE customers.id IN (?)
SELECT order_lines.order_id AS order_lines_order_id, order_lines.id AS order_lines_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.order_id IN (?) ORDER BY order_lines.id
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders
SELECT orders_1.id AS orders_1_id, tags.id AS tags_id, tags.label AS tags_label FROM orders AS orders_1 INNER JOIN order_tags AS order_tags_1 ON orders_1.id = order_tags_1.order_id INNER JOIN tags ON tags.id = order_tags_1.tag_id WHERE orders_1.id IN (?)
-- selects.eager_subquery
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price, anon_1.orders_id AS anon_1_orders_id FROM (SELECT orders.id AS orders_id FROM orders) AS anon_1 INNER JOIN order_lines ON anon_1.orders_id = order_lines.order_id ORDER BY order_lines.id
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders
-- selects.early_return
SELECT orders.id FROM orders WHERE orders.status != ?
SELECT orders.id FROM orders WHERE orders.status = ?
SELECT orders.id FROM orders WHERE orders.status = ? ORDER BY orders.id DESC
SELECT orders.id FROM orders WHERE orders.total > ?
SELECT orders.id FROM orders WHERE orders.total > ? ORDER BY orders.id DESC
-- selects.escaped
SELECT customers.id FROM customers WHERE (customers.full_name LIKE concat('%', ?, '%') ESCAPE '/')
-- selects.everything
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders
-- selects.exists_query
SELECT orders.id FROM orders WHERE (EXISTS (SELECT * FROM order_lines WHERE order_lines.order_id = orders.id)) AND NOT (EXISTS (SELECT reviews.id FROM reviews WHERE reviews.order_id = orders.id))
-- selects.exists_value
SELECT EXISTS (SELECT * FROM customers WHERE customers.email = ?) AS anon_1
-- selects.filter_list
SELECT orders.id FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE orders.id > ?
SELECT orders.id FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE orders.id > ? AND customers.active = false
SELECT orders.id FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE orders.id > ? AND customers.active = true
SELECT orders.id FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE orders.id > ? AND lower(customers.full_name) LIKE lower(?)
SELECT orders.id FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE orders.id > ? AND lower(customers.full_name) LIKE lower(?) AND customers.active = false
SELECT orders.id FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE orders.id > ? AND lower(customers.full_name) LIKE lower(?) AND customers.active = true
SELECT orders.id FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE orders.id > ? AND orders.status = ?
SELECT orders.id FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE orders.id > ? AND orders.status = ? AND customers.active = false
SELECT orders.id FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE orders.id > ? AND orders.status = ? AND customers.active = true
SELECT orders.id FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE orders.id > ? AND orders.status = ? AND lower(customers.full_name) LIKE lower(?)
SELECT orders.id FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE orders.id > ? AND orders.status = ? AND lower(customers.full_name) LIKE lower(?) AND customers.active = false
SELECT orders.id FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE orders.id > ? AND orders.status = ? AND lower(customers.full_name) LIKE lower(?) AND customers.active = true
-- selects.filter_list_and
SELECT orders.id FROM orders
SELECT orders.id FROM orders WHERE orders.note = ?
SELECT orders.id FROM orders WHERE orders.status = ?
SELECT orders.id FROM orders WHERE orders.status = ? AND orders.note = ?
-- selects.filter_list_or
SELECT customers.id FROM customers WHERE customers.email = ?
SELECT customers.id FROM customers WHERE customers.full_name = ?
SELECT customers.id FROM customers WHERE customers.full_name = ? OR customers.email = ?
SELECT customers.id FROM customers WHERE false = 1
-- selects.first
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders ORDER BY orders.placed_at DESC
-- selects.from_subquery
SELECT orders.id, anon_1.pieces FROM orders INNER JOIN (SELECT order_lines.order_id AS order_id, sum(order_lines.quantity) AS pieces FROM order_lines GROUP BY order_lines.order_id) AS anon_1 ON anon_1.order_id = orders.id WHERE anon_1.pieces > ?
-- selects.get_with_options
SELECT order_lines.order_id AS order_lines_order_id, order_lines.id AS order_lines_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.order_id IN (?) ORDER BY order_lines.id
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- selects.group
SELECT customers.full_name, count(orders.id) AS order_count FROM customers INNER JOIN orders ON customers.id = orders.buyer_id GROUP BY customers.id, customers.full_name HAVING count(orders.id) > ? ORDER BY order_count DESC
-- selects.group_by_day
SELECT date(orders.placed_at) AS date_1, count(*) AS count_1 FROM orders GROUP BY date(orders.placed_at) ORDER BY date(orders.placed_at)
-- selects.group_by_part
SELECT EXTRACT(year FROM orders.placed_at) AS anon_1, sum(orders.total) AS sum_1 FROM orders GROUP BY EXTRACT(year FROM orders.placed_at)
-- selects.hybrid
SELECT orders.id FROM orders WHERE orders.status != ?
-- selects.identity_is_no_condition
SELECT orders.id FROM orders WHERE false = 1
-- selects.in_list
SELECT orders.id FROM orders WHERE orders.status IN (?) AND (orders.status NOT IN (?))
SELECT orders.id FROM orders WHERE orders.status IN (?, ?) AND (orders.status NOT IN (?, ?))
SELECT orders.id FROM orders WHERE orders.status IN (NULL) AND (1 != 1) AND (orders.status NOT IN (NULL) OR (1 = 1))
-- selects.in_query
SELECT orders.id FROM orders WHERE orders.buyer_id IN (SELECT customers.id FROM customers WHERE customers.active IS true)
-- selects.inheritance_base
SELECT payments.id, payments.order_id, payments.amount, payments.kind FROM payments WHERE payments.amount > ?
-- selects.inheritance_one_table
SELECT payments.id, payments.order_id, payments.amount, payments.kind, payments.card_number FROM payments WHERE payments.card_number = ? AND payments.kind IN (?)
-- selects.inheritance_own_table
SELECT bank_payments.id, payments.id AS id_1, payments.order_id, payments.amount, payments.kind, bank_payments.iban FROM payments INNER JOIN bank_payments ON payments.id = bank_payments.id WHERE bank_payments.iban = ? AND payments.amount > ?
-- selects.join_alias
SELECT reviews.id, reviews_1.id AS id_1 FROM reviews INNER JOIN reviews AS reviews_1 ON reviews_1.answer_to_id = reviews.id
-- selects.join_entity
SELECT orders.id FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE customers.active = 1
-- selects.join_from
SELECT count(order_lines.id) AS count_1 FROM orders INNER JOIN order_lines ON order_lines.order_id = orders.id
-- selects.join_many_to_many
SELECT orders.id FROM orders INNER JOIN order_tags AS order_tags_1 ON orders.id = order_tags_1.order_id INNER JOIN tags ON tags.id = order_tags_1.tag_id WHERE tags.label = ?
-- selects.join_missing
SELECT orders.id FROM orders, customers WHERE customers.active = 1
-- selects.join_on
SELECT orders.id, reviews.stars FROM orders INNER JOIN reviews ON reviews.order_id = orders.id AND reviews.hidden IS false
-- selects.join_outer
SELECT customers.id, orders.id AS id_1 FROM customers LEFT OUTER JOIN orders ON customers.id = orders.buyer_id LEFT OUTER JOIN order_lines ON orders.id = order_lines.order_id
-- selects.join_relationship
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE customers.email = ?
-- selects.join_table
SELECT orders.id FROM orders INNER JOIN order_tags ON order_tags.order_id = orders.id WHERE order_tags.tag_id = ?
-- selects.labels
SELECT order_lines.sku AS article, order_lines.quantity * order_lines.unit_price AS total FROM order_lines ORDER BY total
-- selects.lazy
SELECT customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at FROM customers WHERE customers.id = ?
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders
-- selects.locks
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders WHERE orders.id = ? FOR UPDATE
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders WHERE orders.id = ? FOR UPDATE SKIP LOCKED
-- selects.null_value
SELECT orders.id FROM orders WHERE orders.note = ? AND orders.note != ?
SELECT orders.id FROM orders WHERE orders.note IS NULL AND orders.note IS NOT NULL
-- selects.nulls
SELECT orders.id FROM orders WHERE orders.note IS NULL AND orders.note IS NULL AND orders.updated_at IS NOT NULL AND orders.updated_at IS NOT NULL
-- selects.one_or_none
SELECT customers.id, customers.full_name, customers.email, customers.active, customers.created_at, customers.updated_at FROM customers WHERE customers.email = ?
-- selects.only_offset
SELECT orders.id FROM orders LIMIT ?, 18446744073709551615
-- selects.optional_loading
SELECT order_lines.order_id AS order_lines_order_id, order_lines.id AS order_lines_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.order_id IN (?) ORDER BY order_lines.id
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at, customers_1.id AS id_1, customers_1.full_name, customers_1.email, customers_1.active, customers_1.created_at AS created_at_1, customers_1.updated_at AS updated_at_1 FROM orders LEFT OUTER JOIN customers AS customers_1 ON customers_1.id = orders.buyer_id
-- selects.order_by_map
SELECT orders.id FROM orders ORDER BY orders.id ASC
SELECT orders.id FROM orders ORDER BY orders.placed_at DESC
SELECT orders.id FROM orders ORDER BY orders.total DESC
-- selects.order_by_name
SELECT orders.id FROM orders ORDER BY orders.buyer_id ASC
SELECT orders.id FROM orders ORDER BY orders.buyer_id DESC
SELECT orders.id FROM orders ORDER BY orders.id ASC
SELECT orders.id FROM orders ORDER BY orders.id DESC
SELECT orders.id FROM orders ORDER BY orders.placed_at ASC
SELECT orders.id FROM orders ORDER BY orders.placed_at DESC
-- selects.order_by_text
SELECT orders.id FROM orders ORDER BY status desc
SELECT orders.id FROM orders ORDER BY total desc
-- selects.orders
SELECT orders.id FROM orders ORDER BY orders.id, orders.total ASC, orders.placed_at DESC, orders.note ASC, orders.note DESC NULLS LAST
-- selects.page
SELECT orders.id FROM orders ORDER BY orders.id LIMIT ?, ?
-- selects.page_with_count
SELECT count(*) AS count_1 FROM (SELECT orders.id AS id, orders.buyer_id AS buyer_id, orders.status AS status, orders.total AS total, orders.note AS note, orders.placed_at AS placed_at, orders.created_at AS created_at, orders.updated_at AS updated_at FROM orders WHERE orders.status = ?) AS anon_1
SELECT count(*) AS count_1 FROM (SELECT orders.id AS id, orders.buyer_id AS buyer_id, orders.status AS status, orders.total AS total, orders.note AS note, orders.placed_at AS placed_at, orders.created_at AS created_at, orders.updated_at AS updated_at FROM orders) AS anon_1
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders ORDER BY orders.placed_at DESC LIMIT ?, ?
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders WHERE orders.status = ? ORDER BY orders.placed_at DESC LIMIT ?, ?
-- selects.pairs
SELECT order_lines.id FROM order_lines WHERE (order_lines.order_id, order_lines.sku) IN ((?, ?), (?, ?))
-- selects.raw_text
select id from orders where status = ?
-- selects.relationship_is
SELECT customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at FROM customers WHERE customers.id = ?
SELECT orders.id FROM orders WHERE ? = orders.buyer_id
-- selects.scalar_subquery
SELECT orders.id, (SELECT count(order_lines.id) AS count_1 FROM order_lines WHERE order_lines.order_id = orders.id) AS line_count FROM orders WHERE (SELECT count(order_lines.id) AS count_1 FROM order_lines WHERE order_lines.order_id = orders.id) > ?
-- selects.search
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE customers.email = ? AND orders.placed_at >= ? ORDER BY orders.placed_at DESC
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE customers.email = ? AND orders.placed_at >= ? ORDER BY orders.placed_at DESC LIMIT ?
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE customers.email = ? ORDER BY orders.placed_at DESC
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE customers.email = ? ORDER BY orders.placed_at DESC LIMIT ?
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE orders.status = ? AND customers.email = ? AND orders.placed_at >= ? ORDER BY orders.placed_at DESC
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE orders.status = ? AND customers.email = ? AND orders.placed_at >= ? ORDER BY orders.placed_at DESC LIMIT ?
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE orders.status = ? AND customers.email = ? ORDER BY orders.placed_at DESC
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE orders.status = ? AND customers.email = ? ORDER BY orders.placed_at DESC LIMIT ?
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders ORDER BY orders.placed_at DESC
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders ORDER BY orders.placed_at DESC LIMIT ?
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders WHERE orders.placed_at >= ? ORDER BY orders.placed_at DESC
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders WHERE orders.placed_at >= ? ORDER BY orders.placed_at DESC LIMIT ?
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders WHERE orders.status = ? AND orders.placed_at >= ? ORDER BY orders.placed_at DESC
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders WHERE orders.status = ? AND orders.placed_at >= ? ORDER BY orders.placed_at DESC LIMIT ?
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders WHERE orders.status = ? ORDER BY orders.placed_at DESC
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders WHERE orders.status = ? ORDER BY orders.placed_at DESC LIMIT ?
-- selects.some_columns
SELECT orders.id, orders.status, orders.total FROM orders
-- selects.sum_or_zero
SELECT coalesce(sum(order_lines.quantity), ?) AS coalesce_1 FROM order_lines
-- selects.ternary
SELECT orders.id FROM orders WHERE orders.buyer_id != ? AND orders.note = ?
SELECT orders.id FROM orders WHERE orders.buyer_id != ? AND orders.note IS NULL
SELECT orders.id FROM orders WHERE orders.buyer_id = ? AND orders.note = ?
SELECT orders.id FROM orders WHERE orders.buyer_id = ? AND orders.note IS NULL
-- selects.texts
SELECT customers.id FROM customers WHERE customers.full_name LIKE ? AND lower(customers.full_name) LIKE lower(?) AND (customers.full_name LIKE concat('%', ?, '%')) AND (lower(customers.full_name) LIKE concat('%', lower(?), '%')) AND (customers.full_name LIKE concat(?, '%')) AND (customers.full_name LIKE concat('%', ?)) AND customers.full_name NOT LIKE ? AND lower(customers.full_name) = ?
-- selects.unions
SELECT orders.id FROM orders WHERE orders.id = ? UNION ALL SELECT order_lines.id FROM order_lines WHERE order_lines.id = ?
-- selects.window
SELECT anon_1.id FROM (SELECT orders.id AS id, row_number() OVER (PARTITION BY orders.buyer_id ORDER BY orders.placed_at DESC) AS `rank` FROM orders) AS anon_1 WHERE anon_1.`rank` = ?
-- selects.with_helper
SELECT reviews.id FROM reviews
SELECT reviews.id FROM reviews WHERE reviews.hidden IS false AND reviews.deleted_at IS NULL
SELECT reviews.id FROM reviews WHERE reviews.hidden IS false AND reviews.deleted_at IS NULL AND reviews.stars = ?
SELECT reviews.id FROM reviews WHERE reviews.stars = ?
-- selects.words
SELECT customers.id FROM customers
SELECT customers.id FROM customers WHERE lower(customers.full_name) LIKE lower(?)
SELECT customers.id FROM customers WHERE lower(customers.full_name) LIKE lower(?) AND lower(customers.full_name) LIKE lower(?)
-- queries.columns
SELECT orders.id AS orders_id, orders.status AS orders_status FROM orders WHERE orders.id IN (?, ?)
-- queries.count
SELECT count(*) AS count_1 FROM (SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.status = ?) AS anon_1
-- queries.count_function
SELECT count(orders.id) AS count_1 FROM orders WHERE orders.note IS NOT NULL
-- queries.delete
DELETE FROM order_lines WHERE order_lines.order_id = ?
DELETE FROM orders WHERE orders.id = ?
-- queries.eager
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at, customers_1.id AS customers_1_id, customers_1.full_name AS customers_1_full_name, customers_1.email AS customers_1_email, customers_1.active AS customers_1_active, customers_1.created_at AS customers_1_created_at, customers_1.updated_at AS customers_1_updated_at FROM orders LEFT OUTER JOIN customers AS customers_1 ON customers_1.id = orders.buyer_id ORDER BY orders.id
-- queries.eager_first
SELECT anon_1.orders_id AS anon_1_orders_id, anon_1.orders_buyer_id AS anon_1_orders_buyer_id, anon_1.orders_status AS anon_1_orders_status, anon_1.orders_total AS anon_1_orders_total, anon_1.orders_note AS anon_1_orders_note, anon_1.orders_placed_at AS anon_1_orders_placed_at, anon_1.orders_created_at AS anon_1_orders_created_at, anon_1.orders_updated_at AS anon_1_orders_updated_at, order_lines_1.id AS order_lines_1_id, order_lines_1.order_id AS order_lines_1_order_id, order_lines_1.sku AS order_lines_1_sku, order_lines_1.quantity AS order_lines_1_quantity, order_lines_1.unit_price AS order_lines_1_unit_price FROM (SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders ORDER BY orders.id DESC LIMIT ?) AS anon_1 LEFT OUTER JOIN order_lines AS order_lines_1 ON anon_1.orders_id = order_lines_1.order_id ORDER BY anon_1.orders_id DESC, order_lines_1.id
-- queries.everything
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders
-- queries.exists
SELECT EXISTS (SELECT 1 FROM customers WHERE customers.email = ?) AS anon_1
-- queries.filter_by_after_join
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE customers.full_name = ?
-- queries.filters_as_list
SELECT orders.id AS orders_id FROM orders WHERE orders.note = ? OR orders.note IS NULL
SELECT orders.id AS orders_id FROM orders WHERE orders.status IN (?)
SELECT orders.id AS orders_id FROM orders WHERE orders.status IN (?) AND (orders.note = ? OR orders.note IS NULL)
SELECT orders.id AS orders_id FROM orders WHERE orders.status IN (?, ?)
SELECT orders.id AS orders_id FROM orders WHERE orders.status IN (?, ?) AND (orders.note = ? OR orders.note IS NULL)
SELECT orders.id AS orders_id FROM orders WHERE true = 1
-- queries.filters_as_names
SELECT orders.id AS orders_id FROM orders
SELECT orders.id AS orders_id FROM orders WHERE orders.note = ?
SELECT orders.id AS orders_id FROM orders WHERE orders.note = ? AND orders.status = ?
SELECT orders.id AS orders_id FROM orders WHERE orders.status = ?
-- queries.first
SELECT customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at FROM customers WHERE customers.email = ? LIMIT ?
-- queries.get
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- queries.group
SELECT customers.full_name AS customers_full_name, sum(orders.total) AS total FROM customers INNER JOIN orders ON customers.id = orders.buyer_id GROUP BY customers.full_name HAVING sum(orders.total) > ? ORDER BY total DESC
-- queries.in_query
SELECT customers.id AS customers_id FROM customers WHERE customers.id IN (SELECT orders.buyer_id FROM orders WHERE orders.status = ?)
-- queries.iterate
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE ? = order_lines.order_id ORDER BY order_lines.id
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders
-- queries.joins
SELECT DISTINCT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders INNER JOIN customers ON orders.buyer_id = customers.id LEFT OUTER JOIN order_lines ON orders.id = order_lines.order_id WHERE customers.active IS true OR order_lines.quantity > ?
-- queries.many_to_many
SELECT orders.id AS orders_id FROM orders WHERE EXISTS (SELECT 1 FROM tags, order_tags WHERE orders.id = order_tags.order_id AND tags.id = order_tags.tag_id AND tags.label = ?)
-- queries.one
SELECT customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at FROM customers WHERE customers.email = ? AND customers.active = true
-- queries.scalar
SELECT max(orders.total) AS max_1 FROM orders
-- queries.search
SELECT customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at FROM customers ORDER BY customers.full_name LIMIT ?
SELECT customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at FROM customers WHERE customers.active = false ORDER BY customers.full_name LIMIT ?
SELECT customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at FROM customers WHERE customers.active = true ORDER BY customers.full_name LIMIT ?
SELECT customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at FROM customers WHERE customers.email = ? AND customers.active = false ORDER BY customers.full_name LIMIT ?
SELECT customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at FROM customers WHERE customers.email = ? AND customers.active = true ORDER BY customers.full_name LIMIT ?
SELECT customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at FROM customers WHERE customers.email = ? ORDER BY customers.full_name LIMIT ?
SELECT customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at FROM customers WHERE lower(customers.full_name) LIKE lower(?) AND customers.active = false ORDER BY customers.full_name LIMIT ?
SELECT customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at FROM customers WHERE lower(customers.full_name) LIKE lower(?) AND customers.active = true ORDER BY customers.full_name LIMIT ?
SELECT customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at FROM customers WHERE lower(customers.full_name) LIKE lower(?) AND customers.email = ? AND customers.active = false ORDER BY customers.full_name LIMIT ?
SELECT customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at FROM customers WHERE lower(customers.full_name) LIKE lower(?) AND customers.email = ? AND customers.active = true ORDER BY customers.full_name LIMIT ?
SELECT customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at FROM customers WHERE lower(customers.full_name) LIKE lower(?) AND customers.email = ? ORDER BY customers.full_name LIMIT ?
SELECT customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at FROM customers WHERE lower(customers.full_name) LIKE lower(?) ORDER BY customers.full_name LIMIT ?
-- queries.search_count
SELECT count(*) AS count_1 FROM (SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE customers.active IS true AND orders.status = ?) AS anon_1
SELECT count(*) AS count_1 FROM (SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE customers.active IS true) AS anon_1
SELECT count(*) AS count_1 FROM (SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.status = ?) AS anon_1
SELECT count(*) AS count_1 FROM (SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders) AS anon_1
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE customers.active IS true AND orders.status = ? LIMIT ?, ?
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE customers.active IS true LIMIT ?, ?
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders LIMIT ?, ?
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.status = ? LIMIT ?, ?
-- queries.self_join
SELECT reviews.id AS reviews_id FROM reviews LEFT OUTER JOIN reviews AS answer ON reviews.id = answer.answer_to_id WHERE answer.id IS NULL
-- queries.slices
SELECT orders.id AS orders_id FROM orders ORDER BY orders.id LIMIT ?, ?
-- queries.subquery
SELECT orders.id AS orders_id FROM orders INNER JOIN (SELECT orders.buyer_id AS buyer_id, max(orders.id) AS newest FROM orders GROUP BY orders.buyer_id) AS anon_1 ON orders.id = anon_1.newest
-- queries.two_entities
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at, customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at FROM orders, customers WHERE orders.buyer_id = customers.id
-- queries.unions
SELECT anon_1.orders_id AS anon_1_orders_id FROM (SELECT orders.id AS orders_id FROM orders WHERE orders.total < ? UNION SELECT orders.id AS orders_id FROM orders WHERE orders.total > ?) AS anon_1
-- queries.update
UPDATE orders SET status=?, updated_at=now() WHERE orders.id = ?
-- queries.update_expression
UPDATE order_lines SET quantity=(order_lines.quantity + ?) WHERE order_lines.sku = ?
-- queries.with_entities
SELECT sum(orders.total) AS sum_1 FROM orders WHERE orders.total > ?
-- changes.add
INSERT INTO customers (full_name, email, active, updated_at) VALUES (?, ?, ?, ?)
SELECT customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at FROM customers WHERE customers.id = ?
-- changes.add_all
INSERT INTO tags (label) VALUES (?)
-- changes.add_and_refresh
INSERT INTO customers (full_name, email, active, updated_at) VALUES (?, ?, ?, ?)
SELECT customers.id, customers.full_name, customers.email, customers.active, customers.created_at, customers.updated_at FROM customers WHERE customers.id = ?
-- changes.add_with_children
INSERT INTO order_lines (order_id, sku, quantity, unit_price) VALUES (?, ?, ?, ?)
INSERT INTO order_tags (order_id, tag_id) VALUES (?, ?)
INSERT INTO orders (buyer_id, status, total, note, placed_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)
INSERT INTO tags (label) VALUES (?)
-- changes.change
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
UPDATE orders SET status=?, note=?, updated_at=now() WHERE orders.id = ?
UPDATE orders SET status=?, updated_at=now() WHERE orders.id = ?
-- changes.change_names
SELECT customers.id, customers.full_name, customers.email, customers.active, customers.created_at, customers.updated_at FROM customers WHERE customers.id = ?
UPDATE customers SET full_name=?, updated_at=now() WHERE customers.id = ?
-- changes.delete_where
DELETE FROM order_lines WHERE order_lines.id IN (?)
DELETE FROM order_lines WHERE order_lines.id IN (?, ?)
DELETE FROM order_lines WHERE order_lines.id IN (NULL) AND (1 != 1)
-- changes.flush_before_query
INSERT INTO tags (label) VALUES (?)
SELECT tags.id, tags.label FROM tags WHERE tags.label = ?
-- changes.insert_from_select
INSERT INTO tags (label) SELECT order_lines.sku FROM order_lines WHERE order_lines.quantity > ?
-- changes.insert_many
INSERT INTO tags (label) VALUES (?)
-- changes.insert_one
INSERT INTO tags (label) VALUES (?)
-- changes.merge
INSERT INTO tags (id, label) VALUES (?, ?)
SELECT tags.id AS tags_id, tags.label AS tags_label FROM tags WHERE tags.id = ?
UPDATE tags SET label=? WHERE tags.id = ?
-- changes.remove
DELETE FROM order_lines WHERE order_lines.id = ?
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
-- changes.remove_cascade
DELETE FROM customers WHERE customers.id = ?
DELETE FROM order_tags WHERE order_tags.order_id = ? AND order_tags.tag_id = ?
DELETE FROM orders WHERE orders.id = ?
DELETE FROM profiles WHERE profiles.customer_id = ?
SELECT customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at FROM customers WHERE customers.id = ?
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE ? = order_lines.order_id ORDER BY order_lines.id
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE ? = orders.buyer_id
SELECT profiles.customer_id AS profiles_customer_id, profiles.motto AS profiles_motto, customers_1.id AS customers_1_id, customers_1.full_name AS customers_1_full_name, customers_1.email AS customers_1_email, customers_1.active AS customers_1_active, customers_1.created_at AS customers_1_created_at, customers_1.updated_at AS customers_1_updated_at FROM profiles LEFT OUTER JOIN customers AS customers_1 ON customers_1.id = profiles.customer_id WHERE profiles.customer_id = ?
SELECT reviews.id AS reviews_id, reviews.order_id AS reviews_order_id, reviews.answer_to_id AS reviews_answer_to_id, reviews.stars AS reviews_stars, reviews.text AS reviews_text, reviews.hidden AS reviews_hidden, reviews.deleted_at AS reviews_deleted_at FROM reviews WHERE ? = reviews.order_id
SELECT tags.id AS tags_id, tags.label AS tags_label FROM tags, order_tags WHERE ? = order_tags.order_id AND tags.id = order_tags.tag_id
UPDATE order_lines SET order_id=? WHERE order_lines.id = ?
UPDATE reviews SET order_id=? WHERE reviews.id = ?
-- changes.remove_with_table
DELETE FROM order_tags WHERE order_tags.order_id = ? AND order_tags.tag_id = ?
DELETE FROM tags WHERE tags.id = ?
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders, order_tags WHERE ? = order_tags.tag_id AND orders.id = order_tags.order_id
SELECT tags.id AS tags_id, tags.label AS tags_label FROM tags WHERE tags.id = ?
-- changes.update_from_subquery
UPDATE orders SET total=(SELECT sum(order_lines.unit_price) AS sum_1 FROM order_lines WHERE order_lines.order_id = orders.id), updated_at=now()
-- changes.update_some
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
UPDATE orders SET status=?, note=?, updated_at=now() WHERE orders.id = ?
UPDATE orders SET status=?, updated_at=now() WHERE orders.id = ?
-- changes.update_where
UPDATE orders SET status=?, total=(orders.total + ?), updated_at=now() WHERE orders.id = ?
UPDATE orders SET status=?, total=(orders.total + ?), updated_at=now() WHERE orders.id = ? AND orders.status = ?
-- CustomerRepository.active_count
SELECT count(*) AS count_1 FROM customers WHERE customers.active IS true AND customers.email IS NOT NULL
-- CustomerRepository.by_email
SELECT customers.id, customers.full_name, customers.email, customers.active, customers.created_at, customers.updated_at FROM customers WHERE customers.email = ?
-- CustomerRepository.get
SELECT customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at FROM customers WHERE customers.id = ?
-- CustomerRepository.list
SELECT customers.id, customers.full_name, customers.email, customers.active, customers.created_at, customers.updated_at FROM customers LIMIT ?, ?
-- OrderRepository.get
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- OrderRepository.list
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders LIMIT ?, ?
-- OrderRepository.search
SELECT order_lines.order_id AS order_lines_order_id, order_lines.id AS order_lines_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.order_id IN (?) ORDER BY order_lines.id
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders ORDER BY orders.id
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders WHERE lower(orders.note) LIKE lower(?) ORDER BY orders.id
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders WHERE orders.status = ? AND lower(orders.note) LIKE lower(?) ORDER BY orders.id
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders WHERE orders.status = ? ORDER BY orders.id
-- web.all_lists
SELECT wish_list.id AS wish_list_id, wish_list.title AS wish_list_title, wish_list.public AS wish_list_public FROM wish_list
-- web.by_id
SELECT wish_list.id AS wish_list_id, wish_list.title AS wish_list_title, wish_list.public AS wish_list_public FROM wish_list WHERE wish_list.id = ?
-- web.by_select
SELECT wish.id, wish.wish_list_id, wish.sku, wish.`rank` FROM wish ORDER BY wish.`rank`
-- web.by_session
SELECT wish.id AS wish_id, wish.wish_list_id AS wish_wish_list_id, wish.sku AS wish_sku, wish.`rank` AS wish_rank FROM wish WHERE wish.sku = ? ORDER BY wish.`rank` DESC
-- web.by_title
SELECT wish_list.id AS wish_list_id, wish_list.title AS wish_list_title, wish_list.public AS wish_list_public FROM wish_list WHERE wish_list.title = ? LIMIT ?
-- web.clear
DELETE FROM wish WHERE wish.wish_list_id = ?
-- web.count_public
SELECT count(*) AS count_1 FROM (SELECT wish_list.id AS wish_list_id, wish_list.title AS wish_list_title, wish_list.public AS wish_list_public FROM wish_list WHERE wish_list.public = true) AS anon_1
-- web.lazy_children
SELECT wish.id AS wish_id, wish.wish_list_id AS wish_wish_list_id, wish.sku AS wish_sku, wish.`rank` AS wish_rank FROM wish WHERE ? = wish.wish_list_id
SELECT wish_list.id AS wish_list_id, wish_list.title AS wish_list_title, wish_list.public AS wish_list_public FROM wish_list WHERE wish_list.id = ?
-- web.rename
SELECT wish_list.id AS wish_list_id, wish_list.title AS wish_list_title, wish_list.public AS wish_list_public FROM wish_list WHERE wish_list.id = ? LIMIT ?
UPDATE wish_list SET title=? WHERE wish_list.id = ?
-- web.search
SELECT count(*) AS count_1 FROM (SELECT wish_list.id AS wish_list_id, wish_list.title AS wish_list_title, wish_list.public AS wish_list_public FROM wish_list WHERE ((wish_list.title LIKE concat('%', ?, '%')) OR (EXISTS (SELECT 1 FROM wish WHERE wish_list.id = wish.wish_list_id AND wish.sku = ?))) AND wish_list.public = false) AS anon_1
SELECT count(*) AS count_1 FROM (SELECT wish_list.id AS wish_list_id, wish_list.title AS wish_list_title, wish_list.public AS wish_list_public FROM wish_list WHERE ((wish_list.title LIKE concat('%', ?, '%')) OR (EXISTS (SELECT 1 FROM wish WHERE wish_list.id = wish.wish_list_id AND wish.sku = ?))) AND wish_list.public = true) AS anon_1
SELECT count(*) AS count_1 FROM (SELECT wish_list.id AS wish_list_id, wish_list.title AS wish_list_title, wish_list.public AS wish_list_public FROM wish_list WHERE (wish_list.title LIKE concat('%', ?, '%')) OR (EXISTS (SELECT 1 FROM wish WHERE wish_list.id = wish.wish_list_id AND wish.sku = ?))) AS anon_1
SELECT count(*) AS count_1 FROM (SELECT wish_list.id AS wish_list_id, wish_list.title AS wish_list_title, wish_list.public AS wish_list_public FROM wish_list WHERE wish_list.public = false) AS anon_1
SELECT count(*) AS count_1 FROM (SELECT wish_list.id AS wish_list_id, wish_list.title AS wish_list_title, wish_list.public AS wish_list_public FROM wish_list WHERE wish_list.public = true) AS anon_1
SELECT count(*) AS count_1 FROM (SELECT wish_list.id AS wish_list_id, wish_list.title AS wish_list_title, wish_list.public AS wish_list_public FROM wish_list) AS anon_1
SELECT wish_list.id AS wish_list_id, wish_list.title AS wish_list_title, wish_list.public AS wish_list_public FROM wish_list ORDER BY wish_list.id DESC LIMIT ?, ?
SELECT wish_list.id AS wish_list_id, wish_list.title AS wish_list_title, wish_list.public AS wish_list_public FROM wish_list WHERE ((wish_list.title LIKE concat('%', ?, '%')) OR (EXISTS (SELECT 1 FROM wish WHERE wish_list.id = wish.wish_list_id AND wish.sku = ?))) AND wish_list.public = false ORDER BY wish_list.id DESC LIMIT ?, ?
SELECT wish_list.id AS wish_list_id, wish_list.title AS wish_list_title, wish_list.public AS wish_list_public FROM wish_list WHERE ((wish_list.title LIKE concat('%', ?, '%')) OR (EXISTS (SELECT 1 FROM wish WHERE wish_list.id = wish.wish_list_id AND wish.sku = ?))) AND wish_list.public = true ORDER BY wish_list.id DESC LIMIT ?, ?
SELECT wish_list.id AS wish_list_id, wish_list.title AS wish_list_title, wish_list.public AS wish_list_public FROM wish_list WHERE (wish_list.title LIKE concat('%', ?, '%')) OR (EXISTS (SELECT 1 FROM wish WHERE wish_list.id = wish.wish_list_id AND wish.sku = ?)) ORDER BY wish_list.id DESC LIMIT ?, ?
SELECT wish_list.id AS wish_list_id, wish_list.title AS wish_list_title, wish_list.public AS wish_list_public FROM wish_list WHERE wish_list.public = false ORDER BY wish_list.id DESC LIMIT ?, ?
SELECT wish_list.id AS wish_list_id, wish_list.title AS wish_list_title, wish_list.public AS wish_list_public FROM wish_list WHERE wish_list.public = true ORDER BY wish_list.id DESC LIMIT ?, ?
