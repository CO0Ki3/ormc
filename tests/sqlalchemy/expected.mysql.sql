-- snippet_1
SELECT orders.id FROM orders
-- snippet_2
SELECT orders.id FROM orders
-- snippet_3
SELECT orders.id FROM orders WHERE true = 1
-- snippet_4
SELECT orders.id FROM orders WHERE orders.id = ?
-- snippet_5
SELECT orders.id FROM orders WHERE (orders.id NOT IN (?))
-- snippet_6
SELECT orders.id FROM orders WHERE (orders.id NOT IN (?))
-- snippet_7
SELECT orders.id FROM orders WHERE orders.note IS NOT NULL AND orders.id != ? AND orders.note NOT LIKE ? AND (orders.note NOT LIKE concat('%', ?, '%')) AND orders.id NOT BETWEEN ? AND ?
-- snippet_8
SELECT orders.id FROM orders WHERE NOT (orders.id = ? AND orders.id = ?) AND orders.id != ? AND orders.id = ?
-- snippet_9
SELECT orders.id FROM orders WHERE orders.id BETWEEN ? AND ? OR orders.id = ?
-- snippet_10
SELECT orders.id FROM orders WHERE (orders.note LIKE concat('%', ?, '%'))
-- snippet_11
SELECT orders.id FROM orders WHERE orders.note LIKE ? OR lower(orders.note) LIKE lower(?)
-- snippet_12
SELECT (orders.id + ?) * ? AS anon_1, orders.id + ? + ? AS anon_2, orders.id - (orders.id - ?) AS anon_3, -(orders.id + ?) AS anon_4, (orders.id * orders.total) / ? AS anon_5 FROM orders
-- snippet_13
SELECT sum(orders.total) / count(orders.id) AS anon_1, sum(orders.total * ?) AS sum_1 FROM orders
-- snippet_14
SELECT count(DISTINCT orders.id) AS count_1, DISTINCT orders.id FROM orders
-- snippet_15
SELECT orders.id AS x FROM orders ORDER BY x
-- snippet_16
SELECT orders.id AS x FROM orders ORDER BY x DESC, orders.id
-- snippet_17
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at, customers.id AS id_1, customers.full_name, customers.email, customers.active, customers.created_at AS created_at_1, customers.updated_at AS updated_at_1 FROM orders INNER JOIN customers ON customers.id = orders.buyer_id
-- snippet_18
SELECT orders.id, customers.id AS id_1, order_lines.id AS id_2 FROM orders INNER JOIN customers ON customers.id = orders.buyer_id INNER JOIN order_lines ON orders.id = order_lines.order_id
-- snippet_19
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders LEFT OUTER JOIN customers ON customers.id = orders.buyer_id
-- snippet_20
SELECT customers.id, customers.full_name, customers.email, customers.active, customers.created_at, customers.updated_at FROM customers INNER JOIN orders ON customers.id = orders.buyer_id INNER JOIN order_lines ON orders.id = order_lines.order_id
-- snippet_21
SELECT now() AS now_1, CURRENT_DATE AS current_date_1, lower(orders.note) AS lower_1, date_trunc(?, orders.placed_at) AS date_trunc_1, rand() AS random_1 FROM orders
-- snippet_22
SELECT count(orders.id) FILTER (WHERE orders.id > ?) AS anon_1 FROM orders
-- snippet_23
SELECT orders.placed_at + interval '1 day' AS anon_1 FROM orders
-- snippet_24
SELECT orders.id FROM orders LIMIT ?, ?
-- snippet_25
SELECT orders.id FROM orders
-- snippet_26
SELECT orders.id FROM orders
-- snippet_27
SELECT orders.id FROM orders GROUP BY orders.id HAVING count(*) > ? AND sum(orders.total) < ?
-- snippet_28
SELECT orders.id FROM orders FOR UPDATE NOWAIT
-- snippet_29
SELECT orders.id FROM orders FOR SHARE
-- snippet_30
SELECT orders.id FROM orders FOR UPDATE OF orders
-- snippet_31
SELECT orders.id FROM orders WHERE a = 1 or b = 2
-- snippet_32
SELECT orders.id FROM orders WHERE orders.id = coalesce(NULL, orders.id)
-- snippet_33
SELECT orders.id FROM orders WHERE orders.id = (SELECT max(orders.id) AS max_1 FROM orders)
-- snippet_34
SELECT orders.id FROM orders WHERE orders.id = (SELECT max(order_lines.id) AS max_1 FROM order_lines WHERE order_lines.order_id = orders.id)
-- snippet_35
SELECT orders.id FROM orders WHERE EXISTS (SELECT order_lines.id FROM order_lines WHERE order_lines.order_id = orders.id)
-- snippet_36
SELECT orders.id FROM orders WHERE EXISTS (SELECT order_lines.id FROM order_lines WHERE order_lines.order_id = orders.id)
-- snippet_37
SELECT orders.id FROM orders WHERE EXISTS (SELECT order_lines.id FROM order_lines WHERE order_lines.order_id = orders.id)
-- snippet_38
SELECT orders.id FROM orders WHERE EXISTS (SELECT * FROM order_lines WHERE order_lines.order_id = orders.id)
-- snippet_39
SELECT orders.id FROM orders INNER JOIN customers ON orders.buyer_id = customers.id LEFT OUTER JOIN order_lines ON order_lines.order_id = orders.id
-- snippet_40
SELECT orders.id FROM orders LEFT OUTER JOIN order_lines ON orders.id = order_lines.order_id
-- snippet_41
SELECT DISTINCT orders.status FROM orders ORDER BY orders.status
-- snippet_42
SELECT CASE orders.id WHEN ? THEN ? ELSE ? END AS k FROM orders
-- snippet_43
SELECT CASE WHEN (orders.id = ?) THEN orders.total END AS anon_1 FROM orders
-- snippet_44
SELECT orders.id FROM orders WHERE orders.status = ? AND orders.status IS NOT NULL
-- snippet_45
SELECT orders.id FROM orders, customers WHERE customers.full_name REGEXP ?
-- snippet_46
SELECT orders.note ->> ? AS anon_1, orders.note ~ ? AS anon_2 FROM orders
-- snippet_47
SELECT count(?) AS count_1, count(?) AS count_3
-- snippet_48
SELECT orders.id FROM orders WHERE date(orders.placed_at) >= ? ORDER BY count(*) DESC
-- snippet_49
SELECT orders.id AS orders_id, customers.id AS customers_id FROM orders INNER JOIN customers ON customers.id = orders.buyer_id
-- snippet_50
SELECT orders.id AS n, count(*) AS count_1, orders.id + ? AS anon_1, CAST(orders.id AS CHAR) AS orders_id, orders.id AS orders_id_1 FROM orders
-- snippet_51
SELECT anon_1.id, anon_1.id_1 FROM (SELECT orders.id AS id, customers.id AS id_1 FROM orders INNER JOIN customers ON customers.id = orders.buyer_id) AS anon_1
-- snippet_52
SELECT anon_1.id, anon_1.id_1, anon_1.count_1, anon_1.anon_2 FROM (SELECT orders.id AS id, customers.id AS id_1, count(*) AS count_1, orders.id + ? AS anon_2 FROM orders INNER JOIN customers ON customers.id = orders.buyer_id) AS anon_1
-- snippet_53
SELECT k.n FROM (SELECT orders.id AS n FROM orders) AS k
-- snippet_54
WITH k AS (SELECT orders.id AS id FROM orders) SELECT k.id FROM k
-- snippet_55
WITH anon_1 AS (SELECT orders.id AS id, max(orders.total) AS max_1 FROM orders GROUP BY orders.id) SELECT anon_1.id, anon_1.max_1 FROM anon_1
-- snippet_56
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders INNER JOIN (SELECT order_lines.order_id AS order_id, sum(order_lines.quantity) AS sum_1 FROM order_lines GROUP BY order_lines.order_id) AS anon_1 ON 1=1
-- snippet_57
SELECT zz.id, zz.buyer_id, zz.status, zz.total, zz.note, zz.placed_at, zz.created_at, zz.updated_at FROM orders AS zz
-- snippet_58
SELECT orders_1.id, orders_2.id AS id_1 FROM orders AS orders_1, orders AS orders_2
-- snippet_59
SELECT orders_1.id AS orders_1_id, orders_1.buyer_id AS orders_1_buyer_id, orders_1.status AS orders_1_status, orders_1.total AS orders_1_total, orders_1.note AS orders_1_note, orders_1.placed_at AS orders_1_placed_at, orders_1.created_at AS orders_1_created_at, orders_1.updated_at AS orders_1_updated_at FROM orders AS orders_1
-- snippet_60
SELECT anon_1.id FROM (SELECT orders.id AS id FROM orders UNION SELECT customers.id AS id FROM customers) AS anon_1
-- snippet_61
SELECT orders.id FROM orders UNION SELECT customers.id FROM customers ORDER BY id LIMIT ?
-- snippet_62
SELECT orders.id FROM orders UNION SELECT customers.id FROM customers
-- snippet_63
SELECT orders.id FROM orders WHERE orders.id IN (SELECT anon_1.id FROM (SELECT customers.id AS id FROM customers UNION SELECT order_lines.id AS id FROM order_lines) AS anon_1)
-- snippet_64
SELECT count(*) AS count_1 FROM (SELECT DISTINCT orders.id AS id FROM orders INNER JOIN customers ON customers.id = orders.buyer_id) AS anon_1
-- snippet_65
SELECT count(*) AS count_1 FROM orders WHERE orders.id = ?
-- snippet_66
SELECT count(orders.id) AS count_1 FROM orders WHERE orders.id = ?
-- snippet_67
SELECT count(*) AS count_1 FROM orders WHERE orders.id = ?
-- snippet_68
SELECT anon_1.orders_id AS anon_1_orders_id, anon_1.orders_buyer_id AS anon_1_orders_buyer_id, anon_1.orders_status AS anon_1_orders_status, anon_1.orders_total AS anon_1_orders_total, anon_1.orders_note AS anon_1_orders_note, anon_1.orders_placed_at AS anon_1_orders_placed_at, anon_1.orders_created_at AS anon_1_orders_created_at, anon_1.orders_updated_at AS anon_1_orders_updated_at, order_lines_1.id AS order_lines_1_id, order_lines_1.order_id AS order_lines_1_order_id, order_lines_1.sku AS order_lines_1_sku, order_lines_1.quantity AS order_lines_1_quantity, order_lines_1.unit_price AS order_lines_1_unit_price FROM (SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ? LIMIT ?) AS anon_1 LEFT OUTER JOIN order_lines AS order_lines_1 ON anon_1.orders_id = order_lines_1.order_id ORDER BY order_lines_1.id
-- snippet_69
SELECT anon_1.orders_id AS anon_1_orders_id, anon_1.orders_buyer_id AS anon_1_orders_buyer_id, anon_1.orders_status AS anon_1_orders_status, anon_1.orders_total AS anon_1_orders_total, anon_1.orders_note AS anon_1_orders_note, anon_1.orders_placed_at AS anon_1_orders_placed_at, anon_1.orders_created_at AS anon_1_orders_created_at, anon_1.orders_updated_at AS anon_1_orders_updated_at, order_lines_1.id AS order_lines_1_id, order_lines_1.order_id AS order_lines_1_order_id, order_lines_1.sku AS order_lines_1_sku, order_lines_1.quantity AS order_lines_1_quantity, order_lines_1.unit_price AS order_lines_1_unit_price FROM (SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders ORDER BY orders.placed_at DESC LIMIT ?, ?) AS anon_1 LEFT OUTER JOIN order_lines AS order_lines_1 ON anon_1.orders_id = order_lines_1.order_id ORDER BY anon_1.orders_placed_at DESC, order_lines_1.id
-- snippet_70
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at, orders_1.id AS orders_1_id, orders_1.buyer_id AS orders_1_buyer_id, orders_1.status AS orders_1_status, orders_1.total AS orders_1_total, orders_1.note AS orders_1_note, orders_1.placed_at AS orders_1_placed_at, orders_1.created_at AS orders_1_created_at, orders_1.updated_at AS orders_1_updated_at, order_lines_1.id AS order_lines_1_id, order_lines_1.order_id AS order_lines_1_order_id, order_lines_1.sku AS order_lines_1_sku, order_lines_1.quantity AS order_lines_1_quantity, order_lines_1.unit_price AS order_lines_1_unit_price FROM orders LEFT OUTER JOIN order_lines AS order_lines_1 ON orders.id = order_lines_1.order_id LEFT OUTER JOIN orders AS orders_1 ON orders_1.id = order_lines_1.order_id ORDER BY order_lines_1.id
-- snippet_71
SELECT customers.id, customers.full_name, customers.email, customers.active, customers.created_at, customers.updated_at, order_lines_1.id AS id_1, order_lines_1.order_id, order_lines_1.sku, order_lines_1.quantity, order_lines_1.unit_price, orders_1.id AS id_2, orders_1.buyer_id, orders_1.status, orders_1.total, orders_1.note, orders_1.placed_at, orders_1.created_at AS created_at_1, orders_1.updated_at AS updated_at_1 FROM customers LEFT OUTER JOIN orders AS orders_1 ON customers.id = orders_1.buyer_id LEFT OUTER JOIN order_lines AS order_lines_1 ON orders_1.id = order_lines_1.order_id ORDER BY order_lines_1.id
-- snippet_72
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at, tags_1.id AS id_1, tags_1.label FROM orders LEFT OUTER JOIN (order_tags AS order_tags_1 INNER JOIN tags AS tags_1 ON tags_1.id = order_tags_1.tag_id) ON orders.id = order_tags_1.order_id
-- snippet_73
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at, customers_1.id AS id_1, customers_1.full_name FROM orders LEFT OUTER JOIN customers AS customers_1 ON customers_1.id = orders.buyer_id
-- snippet_74
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at, customers_1.id AS id_1, customers_1.full_name, customers_1.email, customers_1.active, customers_1.created_at AS created_at_1, customers_1.updated_at AS updated_at_1 FROM orders INNER JOIN customers ON customers.id = orders.buyer_id LEFT OUTER JOIN customers AS customers_1 ON customers_1.id = orders.buyer_id WHERE customers.full_name = ? ORDER BY customers.full_name
-- snippet_75
SELECT anon_1.id, anon_1.buyer_id, anon_1.status, anon_1.total, anon_1.note, anon_1.placed_at, anon_1.created_at, anon_1.updated_at, order_lines_1.id AS id_1, order_lines_1.order_id, order_lines_1.sku, order_lines_1.quantity, order_lines_1.unit_price FROM (SELECT DISTINCT orders.id AS id, orders.buyer_id AS buyer_id, orders.status AS status, orders.total AS total, orders.note AS note, orders.placed_at AS placed_at, orders.created_at AS created_at, orders.updated_at AS updated_at FROM orders) AS anon_1 LEFT OUTER JOIN order_lines AS order_lines_1 ON anon_1.id = order_lines_1.order_id ORDER BY order_lines_1.id
-- snippet_76
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at, customers_1.id AS id_1, customers_1.full_name, customers_1.email, customers_1.active, customers_1.created_at AS created_at_1, customers_1.updated_at AS updated_at_1 FROM orders LEFT OUTER JOIN customers AS customers_1 ON customers_1.id = orders.buyer_id LIMIT ?
-- snippet_77
SELECT profiles.customer_id, profiles.motto, customers_1.id, customers_1.full_name, customers_1.email, customers_1.active, customers_1.created_at, customers_1.updated_at FROM profiles LEFT OUTER JOIN customers AS customers_1 ON customers_1.id = profiles.customer_id
-- snippet_78
SELECT profiles.motto AS profiles_motto FROM profiles
-- snippet_79
SELECT profiles.customer_id AS profiles_customer_id, profiles.motto AS profiles_motto, customers_1.id AS customers_1_id, customers_1.full_name AS customers_1_full_name, customers_1.email AS customers_1_email, customers_1.active AS customers_1_active, customers_1.created_at AS customers_1_created_at, customers_1.updated_at AS customers_1_updated_at FROM profiles LEFT OUTER JOIN customers AS customers_1 ON customers_1.id = profiles.customer_id WHERE profiles.motto = ? LIMIT ?
-- snippet_80
SELECT customers.id, customers.full_name, customers.email, customers.active, customers.created_at, customers.updated_at, profiles_1.customer_id, profiles_1.motto FROM customers LEFT OUTER JOIN profiles AS profiles_1 ON customers.id = profiles_1.customer_id
-- snippet_81
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at, count(order_lines.id) AS count_1 FROM orders LEFT OUTER JOIN order_lines ON orders.id = order_lines.order_id GROUP BY orders.id
-- snippet_82
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders WHERE orders.status = ? AND orders.note IS NULL
-- snippet_83
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE customers.full_name = ?
-- snippet_84
SELECT orders.id FROM orders WHERE orders.buyer_id IS NULL
-- snippet_85
SELECT orders.id FROM orders WHERE orders.buyer_id IS NOT NULL
-- snippet_86
SELECT orders.id FROM orders WHERE (EXISTS (SELECT 1 FROM customers WHERE customers.id = orders.buyer_id)) AND (EXISTS (SELECT 1 FROM order_lines WHERE orders.id = order_lines.order_id))
-- snippet_87
SELECT orders.id FROM orders WHERE orders.buyer_id IN (?) AND orders.id = true
-- snippet_88
SELECT bank_payments.id FROM payments INNER JOIN bank_payments ON payments.id = bank_payments.id WHERE payments.amount > ?
-- snippet_89
SELECT payments.id FROM payments WHERE payments.kind IN (?)
-- snippet_90
SELECT payments.id AS payments_id, payments.order_id AS payments_order_id, payments.amount AS payments_amount, payments.kind AS payments_kind, payments.card_number AS payments_card_number FROM payments WHERE payments.kind IN (?)
-- snippet_91
SELECT bank_payments.id AS bank_payments_id, payments.id AS payments_id, payments.order_id AS payments_order_id, payments.amount AS payments_amount, payments.kind AS payments_kind, bank_payments.iban AS bank_payments_iban FROM payments INNER JOIN bank_payments ON payments.id = bank_payments.id
-- snippet_92
SELECT orders.id FROM orders, customers WHERE orders.status != ? AND customers.active = 1
-- snippet_93
SELECT orders.total / orders.id AS anon_1, orders.id / orders.id AS anon_2, orders.total / orders.total AS anon_3, orders.id / avg(orders.id) AS anon_4, FLOOR(orders.total / ?) AS anon_5, orders.id / ? AS anon_6 FROM orders
-- snippet_94
SELECT concat(orders.note, ?, orders.note) AS anon_1, orders.id + ? AS anon_2, concat(orders.note, ?) AS anon_3, concat(orders.note, ?) AS concat_1 FROM orders
-- snippet_95
SELECT orders.id FROM orders, customers WHERE orders.buyer_id = customers.id
UPDATE orders, customers SET orders.status=?, orders.updated_at=now() WHERE orders.buyer_id = customers.id
-- snippet_96
UPDATE orders SET note=?, updated_at=now()
-- snippet_97
UPDATE orders SET status=?, note=(concat(orders.note, ?)), updated_at=now()
-- snippet_98
DELETE FROM orders WHERE orders.id = ? AND orders.note IS NULL
-- snippet_99
INSERT INTO tags (label) VALUES (?), (?)
-- snippet_100
INSERT INTO orders (status, total, note) VALUES (?, ?, ?)
-- snippet_101
INSERT INTO order_tags (order_id, tag_id) VALUES (?, ?)
-- snippet_102
SELECT order_tags.order_id, order_tags.tag_id FROM order_tags WHERE order_tags.order_id = ?
-- snippet_103
SELECT order_tags.tag_id, tags.label FROM order_tags INNER JOIN tags ON tags.id = order_tags.tag_id
-- snippet_104
SELECT orders.id FROM orders ORDER BY orders.placed_at DESC NULLS FIRST, orders.id ASC NULLS LAST, -orders.id, lower(orders.note) DESC
-- snippet_105
SELECT orders.id FROM orders ORDER BY orders.id DESC, orders.id IS NULL, orders.id = ?
-- snippet_106
SELECT row_number() OVER (ORDER BY orders.id) AS n, sum(orders.total) OVER (PARTITION BY orders.id, orders.note ORDER BY orders.id DESC) AS anon_1, rank() OVER () AS anon_2 FROM orders
-- snippet_107
SELECT count(*), x, count(*) AS count_1
-- snippet_108
SELECT 1
-- snippet_109
SELECT 1
-- snippet_110
SELECT orders.id FROM orders WHERE orders.id = ?
-- snippet_111
SELECT orders.id FROM orders WHERE NOT (EXISTS (SELECT * FROM order_lines WHERE order_lines.order_id = orders.id))
-- snippet_112
SELECT orders.id FROM orders WHERE orders.id = any(orders.id) AND orders.note = now()
-- snippet_113
SELECT json_extract(orders.note, ?) AS json_extract_1, group_concat(orders.note) AS group_concat_1, string_agg(orders.note, ?) AS string_agg_1 FROM orders
-- snippet_114
SELECT orders.id FROM orders WHERE (orders.note LIKE concat(?, '%') ESCAPE '/') AND (lower(orders.note) LIKE concat(lower(?), '%')) AND (lower(orders.note) LIKE concat('%', lower(?))) AND (lower(orders.note) LIKE concat('%', lower(?), '%') ESCAPE '/') AND lower(orders.note) LIKE lower(?) ESCAPE '/'
-- snippet_115
SELECT distinct(orders.id) AS distinct_1, count(distinct(orders.id)) AS count_1 FROM orders
-- snippet_116
SELECT CAST(orders.id AS CHAR) AS orders_id, orders.id AS orders_id_1, lower(orders.note) AS lower_1, orders.id + ? AS anon_1, orders.id AS q, orders.id AS orders_id__1 FROM orders
-- snippet_117
SELECT orders.id AS orders_id, orders.id AS orders_id__1 FROM orders
-- snippet_118
SELECT orders.id AS orders_id, customers.active AS customers_active FROM orders INNER JOIN order_lines ON orders.id = order_lines.order_id, customers
-- snippet_119
SELECT orders.id, customers.active FROM orders INNER JOIN order_lines ON orders.id = order_lines.order_id, customers
-- snippet_120
SELECT orders.id FROM orders INNER JOIN order_lines ON orders.id = order_lines.order_id, customers WHERE customers.active = 1
-- snippet_121
SELECT orders.id FROM orders ORDER BY orders.id
-- snippet_122
SELECT orders.id AS n FROM orders GROUP BY n ORDER BY orders.id
-- snippet_123
SELECT date(orders.placed_at) AS day, count(*) AS count_1 FROM orders GROUP BY date(orders.placed_at) ORDER BY day
-- snippet_124
SELECT count(*) AS count_1 GROUP BY date(orders.placed_at) ORDER BY date(orders.placed_at) DESC
-- snippet_125
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.buyer_id IN (SELECT customers.id FROM customers WHERE customers.active = 1)
-- snippet_126
SELECT orders.id FROM orders WHERE orders.id IN (SELECT customers.id FROM customers)
UPDATE orders SET note=?, updated_at=now() WHERE orders.id IN (SELECT customers.id FROM customers)
-- snippet_127
SELECT orders.id FROM orders WHERE lower(orders.note) = ?
UPDATE orders SET note=?, updated_at=now() WHERE lower(orders.note) = ?
-- snippet_128
SELECT orders.id FROM orders WHERE orders.note LIKE ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.note LIKE ?
-- snippet_129
DELETE FROM orders WHERE orders.id IN (SELECT customers.id FROM customers)
SELECT orders.id FROM orders WHERE orders.id IN (SELECT customers.id FROM customers)
-- snippet_130
DELETE FROM orders WHERE EXISTS (SELECT 1 FROM customers WHERE customers.id = orders.buyer_id AND customers.full_name = ?)
SELECT orders.id FROM orders WHERE EXISTS (SELECT 1 FROM customers WHERE customers.id = orders.buyer_id AND customers.full_name = ?)
-- snippet_131
UPDATE orders SET note=?, updated_at=now() WHERE orders.placed_at < ? AND orders.note IS NULL
-- snippet_132
SELECT orders.id FROM orders WHERE orders.placed_at < now()
UPDATE orders SET note=?, updated_at=now() WHERE orders.placed_at < now()
-- snippet_133
SELECT orders.id FROM orders WHERE (orders.note LIKE concat('%', ?, '%'))
UPDATE orders SET note=?, updated_at=now() WHERE (orders.note LIKE concat('%', ?, '%'))
-- snippet_134
SELECT orders.id FROM orders WHERE orders.id BETWEEN ? AND ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id BETWEEN ? AND ?
-- snippet_135
UPDATE orders SET note=?, updated_at=now() WHERE orders.id + ? > ? RETURNING orders.id
-- snippet_136
INSERT INTO tags (label) VALUES (?) RETURNING tags.id
-- snippet_137
INSERT INTO tags (label) VALUES (?)
-- snippet_138
INSERT INTO tags (label) VALUES (?)
-- snippet_139
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ? LIMIT ? FOR UPDATE
-- snippet_140
SELECT count(orders.id) AS count_1 FROM orders
-- snippet_141
SELECT count(*) AS count_1 FROM (SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE orders.id = ?) AS anon_1
-- snippet_142
SELECT count(*) AS count_1 FROM (SELECT DISTINCT orders.id AS orders_id FROM orders) AS anon_1
-- snippet_143
SELECT count(*) AS count_1 FROM (SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders) AS anon_1
-- snippet_144
SELECT count(*) AS count_1 FROM (SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders ORDER BY orders.id LIMIT ?) AS anon_1
-- snippet_145
SELECT count(*) AS count_1 FROM (SELECT count(orders.id) AS count_2 FROM orders) AS anon_1
-- snippet_146
SELECT EXISTS (SELECT 1 FROM orders WHERE orders.id = ?) AS anon_1
-- snippet_147
SELECT EXISTS (SELECT 1 FROM orders WHERE orders.id = ?) AS anon_1
-- snippet_148
SELECT orders.id AS orders_id FROM orders WHERE orders.id = ?
-- snippet_149
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- snippet_150
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders LIMIT ?
-- snippet_151
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- snippet_152
SELECT profiles.customer_id AS profiles_customer_id, profiles.motto AS profiles_motto, customers_1.id AS customers_1_id, customers_1.full_name AS customers_1_full_name, customers_1.email AS customers_1_email, customers_1.active AS customers_1_active, customers_1.created_at AS customers_1_created_at, customers_1.updated_at AS customers_1_updated_at FROM profiles LEFT OUTER JOIN customers AS customers_1 ON customers_1.id = profiles.customer_id WHERE profiles.customer_id = ?
-- snippet_153
select * from orders
-- snippet_154
SELECT anon_1.orders_id AS anon_1_orders_id, anon_1.orders_buyer_id AS anon_1_orders_buyer_id, anon_1.orders_status AS anon_1_orders_status, anon_1.orders_total AS anon_1_orders_total, anon_1.orders_note AS anon_1_orders_note, anon_1.orders_placed_at AS anon_1_orders_placed_at, anon_1.orders_created_at AS anon_1_orders_created_at, anon_1.orders_updated_at AS anon_1_orders_updated_at FROM (SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders UNION ALL SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders) AS anon_1
-- snippet_155
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ? LIMIT ?
-- snippet_156
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders LIMIT ?, ?
-- snippet_157
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders LIMIT ?
-- snippet_158
SELECT customers_1.full_name AS customers_1_full_name FROM customers AS customers_1
-- snippet_159
SELECT customers.full_name AS x, count(orders.id) AS c FROM customers LEFT OUTER JOIN orders ON orders.buyer_id = customers.id GROUP BY customers.id ORDER BY c DESC
-- snippet_160
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders INNER JOIN order_lines ON orders.id = order_lines.order_id INNER JOIN customers ON customers.id = orders.buyer_id WHERE order_lines.sku = ?
-- snippet_161
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders INNER JOIN order_lines ON orders.id = order_lines.order_id WHERE order_lines.sku = ? GROUP BY orders.id HAVING count(order_lines.id) > ?
-- snippet_162
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM customers INNER JOIN orders ON customers.id = orders.buyer_id
-- snippet_163
SELECT customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at FROM customers LEFT OUTER JOIN orders ON orders.buyer_id = customers.id AND orders.note = ?
-- snippet_164
SELECT customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at, profiles_1.customer_id AS profiles_1_customer_id, profiles_1.motto AS profiles_1_motto FROM customers LEFT OUTER JOIN profiles AS profiles_1 ON customers.id = profiles_1.customer_id WHERE customers.id IN (?)
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders
-- snippet_165
SELECT order_lines.order_id AS order_lines_order_id, order_lines.id AS order_lines_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.order_id IN (?) ORDER BY order_lines.id
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id IN (?)
-- snippet_166
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id IN (?)
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at, order_lines_1.id AS order_lines_1_id, order_lines_1.order_id AS order_lines_1_order_id, order_lines_1.sku AS order_lines_1_sku, order_lines_1.quantity AS order_lines_1_quantity, order_lines_1.unit_price AS order_lines_1_unit_price FROM orders LEFT OUTER JOIN order_lines AS order_lines_1 ON orders.id = order_lines_1.order_id ORDER BY order_lines_1.id
-- snippet_167
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at, orders_1.id AS orders_1_id, orders_1.buyer_id AS orders_1_buyer_id, orders_1.status AS orders_1_status, orders_1.total AS orders_1_total, orders_1.note AS orders_1_note, orders_1.placed_at AS orders_1_placed_at, orders_1.created_at AS orders_1_created_at, orders_1.updated_at AS orders_1_updated_at, customers_1.id AS customers_1_id, customers_1.full_name AS customers_1_full_name, customers_1.email AS customers_1_email, customers_1.active AS customers_1_active, customers_1.created_at AS customers_1_created_at, customers_1.updated_at AS customers_1_updated_at FROM orders LEFT OUTER JOIN customers AS customers_1 ON customers_1.id = orders.buyer_id LEFT OUTER JOIN orders AS orders_1 ON customers_1.id = orders_1.buyer_id
-- snippet_168
SELECT customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at, orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders INNER JOIN customers ON customers.id = orders.buyer_id
-- snippet_169
SELECT anon_1.orders_id AS anon_1_orders_id, anon_1.orders_buyer_id AS anon_1_orders_buyer_id, anon_1.orders_status AS anon_1_orders_status, anon_1.orders_total AS anon_1_orders_total, anon_1.orders_note AS anon_1_orders_note, anon_1.orders_placed_at AS anon_1_orders_placed_at, anon_1.orders_created_at AS anon_1_orders_created_at, anon_1.orders_updated_at AS anon_1_orders_updated_at, anon_1.lower_1 AS anon_1_lower_1, order_lines_1.id AS order_lines_1_id, order_lines_1.order_id AS order_lines_1_order_id, order_lines_1.sku AS order_lines_1_sku, order_lines_1.quantity AS order_lines_1_quantity, order_lines_1.unit_price AS order_lines_1_unit_price FROM (SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at, lower(orders.note) AS lower_1 FROM orders ORDER BY lower(orders.note) LIMIT ?) AS anon_1 LEFT OUTER JOIN order_lines AS order_lines_1 ON anon_1.orders_id = order_lines_1.order_id ORDER BY anon_1.lower_1, order_lines_1.id
-- snippet_170
SELECT anon_1.orders_id AS anon_1_orders_id, anon_1.orders_buyer_id AS anon_1_orders_buyer_id, anon_1.orders_status AS anon_1_orders_status, anon_1.orders_total AS anon_1_orders_total, anon_1.orders_note AS anon_1_orders_note, anon_1.orders_placed_at AS anon_1_orders_placed_at, anon_1.orders_created_at AS anon_1_orders_created_at, anon_1.orders_updated_at AS anon_1_orders_updated_at, anon_1.customers_full_name AS anon_1_customers_full_name, order_lines_1.id AS order_lines_1_id, order_lines_1.order_id AS order_lines_1_order_id, order_lines_1.sku AS order_lines_1_sku, order_lines_1.quantity AS order_lines_1_quantity, order_lines_1.unit_price AS order_lines_1_unit_price FROM (SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at, customers.full_name AS customers_full_name FROM orders INNER JOIN customers ON customers.id = orders.buyer_id ORDER BY customers.full_name LIMIT ?) AS anon_1 LEFT OUTER JOIN order_lines AS order_lines_1 ON anon_1.orders_id = order_lines_1.order_id ORDER BY anon_1.customers_full_name, order_lines_1.id
-- snippet_171
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at, count(order_lines.id) AS count_1, customers_1.id AS customers_1_id, customers_1.full_name AS customers_1_full_name, customers_1.email AS customers_1_email, customers_1.active AS customers_1_active, customers_1.created_at AS customers_1_created_at, customers_1.updated_at AS customers_1_updated_at FROM orders INNER JOIN order_lines ON orders.id = order_lines.order_id LEFT OUTER JOIN customers AS customers_1 ON customers_1.id = orders.buyer_id
-- snippet_172
SELECT orders.id AS orders_id FROM orders
-- snippet_173
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders
-- snippet_174
SELECT order_lines.sku AS order_lines_sku FROM order_lines WHERE EXISTS (SELECT 1 FROM orders WHERE orders.id = order_lines.order_id AND (EXISTS (SELECT 1 FROM customers WHERE customers.id = orders.buyer_id AND customers.full_name = ?)))
-- snippet_175
SELECT payments.id AS payments_id, payments.order_id AS payments_order_id, payments.amount AS payments_amount, payments.kind AS payments_kind FROM payments INNER JOIN orders ON orders.id = payments.order_id
-- snippet_176
SELECT bank_payments.id AS bank_payments_id, payments.id AS payments_id, payments.order_id AS payments_order_id, payments.amount AS payments_amount, payments.kind AS payments_kind, bank_payments.iban AS bank_payments_iban FROM payments INNER JOIN bank_payments ON payments.id = bank_payments.id INNER JOIN orders ON orders.id = payments.order_id
-- snippet_177
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders INNER JOIN (payments INNER JOIN bank_payments ON payments.id = bank_payments.id) ON payments.order_id = orders.id
-- snippet_178
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders INNER JOIN payments ON orders.id = payments.order_id AND payments.kind IN (?)
-- snippet_179
SELECT DISTINCT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders INNER JOIN order_lines ON orders.id = order_lines.order_id WHERE order_lines.sku = ? ORDER BY orders.id LIMIT ?
-- snippet_180
SELECT coalesce(sum(orders.total), ?) AS coalesce_1, coalesce(avg(orders.total), ?) AS coalesce_3 FROM orders
-- snippet_181
SELECT coalesce(sum(orders.total), ?) AS a, coalesce(avg(orders.total), ?) AS coalesce_2 FROM orders
-- snippet_182
SELECT count(orders.id) AS count_1, sum(CASE WHEN (orders.status = ?) THEN ? ELSE ? END) AS sum_1, sum(CASE WHEN (orders.status = ?) THEN orders.total ELSE ? END) AS p FROM orders
-- snippet_183
SELECT sum(orders.total) FILTER (WHERE orders.status = ?) AS p FROM orders
-- snippet_184
SELECT customers.id, count(orders.id) AS n FROM customers LEFT OUTER JOIN orders ON orders.buyer_id = customers.id AND orders.status = ? GROUP BY customers.id HAVING count(orders.id) >= ? ORDER BY count(orders.id) DESC, customers.full_name
-- snippet_185
SELECT customers.id, customers.full_name, customers.email, customers.active, customers.created_at, customers.updated_at FROM customers WHERE customers.id IN (SELECT orders.buyer_id FROM orders WHERE orders.total > ? GROUP BY orders.buyer_id HAVING count(*) > ?)
-- snippet_186
SELECT customers.id, customers.full_name, customers.email, customers.active, customers.created_at, customers.updated_at FROM customers WHERE (customers.id NOT IN (SELECT orders.buyer_id FROM orders))
-- snippet_187
SELECT customers.id, customers.full_name, customers.email, customers.active, customers.created_at, customers.updated_at FROM customers WHERE EXISTS (SELECT 1 FROM orders WHERE customers.id = orders.buyer_id AND orders.status IN (?))
-- snippet_188
SELECT customers.id, customers.full_name, customers.email, customers.active, customers.created_at, customers.updated_at FROM customers WHERE EXISTS (SELECT 1 FROM orders WHERE customers.id = orders.buyer_id AND orders.total > ? AND orders.note IS NOT NULL)
-- snippet_189
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders WHERE EXISTS (SELECT 1 FROM tags, order_tags WHERE orders.id = order_tags.order_id AND tags.id = order_tags.tag_id AND tags.label IN (?, ?))
-- snippet_190
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders WHERE (EXISTS (SELECT 1 FROM order_lines WHERE orders.id = order_lines.order_id AND order_lines.quantity > ?)) AND (EXISTS (SELECT 1 FROM customers WHERE customers.id = orders.buyer_id AND lower(customers.email) LIKE lower(?)))
-- snippet_191
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at, customers.full_name FROM orders INNER JOIN customers ON orders.buyer_id = customers.id WHERE lower(customers.full_name) LIKE lower(?) OR lower(customers.email) LIKE lower(?)
-- snippet_192
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders LEFT OUTER JOIN customers ON customers.id = orders.buyer_id WHERE orders.id = ?
-- snippet_193
SELECT orders.id, customers.full_name AS customer FROM orders INNER JOIN customers ON customers.id = orders.buyer_id ORDER BY customer
-- snippet_194
SELECT count(*) AS count_1 FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE customers.active = true
-- snippet_195
SELECT count(DISTINCT orders.buyer_id) AS count_1 FROM orders
-- snippet_196
SELECT count(DISTINCT orders.buyer_id) AS count_1 FROM orders
-- snippet_197
SELECT date(orders.placed_at) AS d, count(orders.id) AS n FROM orders GROUP BY date(orders.placed_at) ORDER BY date(orders.placed_at)
-- snippet_198
SELECT EXTRACT(month FROM orders.placed_at) AS m, sum(orders.total) AS sum_1 FROM orders GROUP BY m ORDER BY m
-- snippet_199
SELECT EXTRACT(year FROM orders.placed_at) AS anon_1 FROM orders
-- snippet_200
SELECT to_char(orders.placed_at, ?) AS m FROM orders GROUP BY to_char(orders.placed_at, ?)
-- snippet_201
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders ORDER BY CASE WHEN (orders.status = ?) THEN ? ELSE ? END, orders.id
-- snippet_202
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders ORDER BY rand() LIMIT ?
-- snippet_203
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders WHERE orders.id = ? AND orders.note = ?
-- snippet_204
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders WHERE orders.id = ? AND (orders.note = ? OR orders.note = ?) AND orders.total >= ?
-- snippet_205
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders WHERE orders.id = ? AND orders.note = ? OR orders.id = ? AND orders.note = ?
-- snippet_206
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders WHERE orders.id = ? AND orders.note = ? OR orders.id = ?
-- snippet_207
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders WHERE NOT (orders.id = ? OR orders.id = ?)
-- snippet_208
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders WHERE orders.note IS NULL OR orders.note = ?
-- snippet_209
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders WHERE (lower(orders.note) LIKE concat('%', ?, '%')) AND lower(orders.note) LIKE ? AND length(orders.note) > ?
-- snippet_210
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE lower(customers.full_name) = lower(?)
-- snippet_211
SELECT orders.id FROM orders WHERE orders.total BETWEEN ? AND ? AND orders.total > orders.id AND orders.total * ? > ? AND orders.total - ? < orders.id
-- snippet_212
SELECT orders.id FROM orders WHERE orders.placed_at >= ? AND orders.placed_at < ?
-- snippet_213
SELECT ? AS kind, orders.id FROM orders UNION ALL SELECT ? AS kind, customers.id FROM customers ORDER BY kind
-- snippet_214
SELECT anon_1.a FROM (SELECT orders.id AS a FROM orders UNION SELECT customers.id AS a FROM customers) AS anon_1
-- snippet_215
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders INNER JOIN (SELECT orders.buyer_id AS buyer_id, max(orders.placed_at) AS last FROM orders GROUP BY orders.buyer_id) AS anon_1 ON orders.buyer_id = anon_1.buyer_id AND orders.placed_at = anon_1.last
-- snippet_216
WITH counts AS (SELECT orders.buyer_id AS buyer_id, count(orders.id) AS n FROM orders GROUP BY orders.buyer_id) SELECT customers.id, customers.full_name, customers.email, customers.active, customers.created_at, customers.updated_at, counts.n FROM customers LEFT OUTER JOIN counts ON counts.buyer_id = customers.id
-- snippet_217
SELECT orders_1.id, orders_2.id AS id_1 FROM orders AS orders_1 INNER JOIN orders AS orders_2 ON orders_1.buyer_id = orders_2.buyer_id WHERE orders_1.id < orders_2.id
-- snippet_218
SELECT orders.id, buyer.full_name FROM orders INNER JOIN customers AS buyer ON orders.buyer_id = buyer.id
-- snippet_219
SELECT orders.id FROM orders INNER JOIN customers AS customers_1 ON customers_1.id = orders.buyer_id WHERE customers_1.full_name = ?
-- snippet_220
SELECT orders.id FROM orders INNER JOIN customers AS customers_1 ON customers_1.id = orders.buyer_id WHERE customers_1.full_name = ?
-- snippet_221
SELECT customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at, anon_1.n AS anon_1_n FROM customers LEFT OUTER JOIN (SELECT orders.buyer_id AS buyer_id, count(?) AS n FROM orders GROUP BY orders.buyer_id) AS anon_1 ON customers.id = anon_1.buyer_id ORDER BY customers.id
-- snippet_222
SELECT count(*) AS count_1 FROM (SELECT orders.id AS id, orders.buyer_id AS buyer_id, orders.status AS status, orders.total AS total, orders.note AS note, orders.placed_at AS placed_at, orders.created_at AS created_at, orders.updated_at AS updated_at FROM orders WHERE orders.id > ?) AS anon_1
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders WHERE orders.id > ? LIMIT ?, ?
-- snippet_223
SELECT count(orders.id) AS count_1 FROM orders WHERE orders.id > ?
-- snippet_224
SELECT count(*) AS count_1 FROM orders WHERE orders.id > ?
-- snippet_225
SELECT count(orders.id) AS count_1 FROM orders WHERE orders.id > ?
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id > ? ORDER BY orders.id DESC LIMIT ?, ?
-- snippet_226
SELECT orders.status AS orders_status, count(orders.id) AS count_1 FROM orders GROUP BY orders.status
-- snippet_227
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders INNER JOIN customers ON customers.id = orders.buyer_id WHERE customers.full_name = ? AND orders.id > ? ORDER BY orders.placed_at DESC LIMIT ?
-- snippet_228
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders LEFT OUTER JOIN order_lines ON orders.id = order_lines.order_id GROUP BY orders.id ORDER BY sum(order_lines.quantity) DESC LIMIT ?
-- snippet_229
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at, customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at, order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM orders INNER JOIN customers ON customers.id = orders.buyer_id INNER JOIN order_lines ON order_lines.order_id = orders.id WHERE orders.id = ?
-- snippet_230
SELECT sum(order_lines.quantity * order_lines.unit_price) AS sum_1 FROM order_lines WHERE order_lines.order_id = ?
-- snippet_231
SELECT sum(order_lines.quantity * order_lines.unit_price) AS t, order_lines.order_id AS order_lines_order_id FROM order_lines GROUP BY order_lines.order_id
-- snippet_232
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id IN (?, ?) AND orders.status IN (?)
-- snippet_233
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE (orders.id NOT IN (?, ?))
-- snippet_234
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE EXISTS (SELECT 1 FROM customers WHERE customers.id = orders.buyer_id AND customers.full_name LIKE ?)
-- snippet_235
SELECT customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at FROM customers WHERE EXISTS (SELECT 1 FROM orders WHERE customers.id = orders.buyer_id)
-- snippet_236
SELECT tags.id AS tags_id, tags.label AS tags_label FROM tags INNER JOIN order_tags AS order_tags_1 ON tags.id = order_tags_1.tag_id INNER JOIN orders ON orders.id = order_tags_1.order_id WHERE orders.id = ?
-- snippet_237
SELECT tags.id AS tags_id, tags.label AS tags_label FROM tags INNER JOIN order_tags ON tags.id = order_tags.tag_id WHERE order_tags.order_id = ?
-- snippet_238
SELECT count(*) AS count_1 FROM (SELECT tags.id AS tags_id, tags.label AS tags_label FROM tags INNER JOIN order_tags ON tags.id = order_tags.tag_id WHERE order_tags.order_id = ?) AS anon_1
-- snippet_239
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
UPDATE orders SET total=(orders.total + ?), note=?, updated_at=now() WHERE orders.id = ?
-- snippet_240
SELECT orders.id FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- snippet_241
DELETE FROM orders WHERE orders.id IN (?)
SELECT orders.id FROM orders WHERE orders.id IN (?)
-- snippet_242
DELETE FROM order_lines
-- snippet_243
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.total > ? LIMIT ? FOR UPDATE SKIP LOCKED
-- snippet_244
SELECT orders.id FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- snippet_245
UPDATE orders SET status=?, note=?, updated_at=now() WHERE orders.id = ? AND orders.status = ?
-- snippet_246
DELETE FROM order_tags WHERE order_tags.order_id = ?
-- snippet_247
INSERT INTO order_tags (order_id, tag_id) VALUES (?, ?)
-- snippet_248
DELETE FROM order_tags WHERE order_tags.order_id = ? AND order_tags.tag_id = ?
-- snippet_249
SELECT order_tags.order_id, order_tags.tag_id FROM order_tags WHERE order_tags.order_id = ?
-- snippet_250
UPDATE order_tags SET tag_id=? WHERE order_tags.order_id = ?
-- snippet_251
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- snippet_252
DELETE FROM order_lines WHERE order_lines.id = ?
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ? LIMIT ?
-- snippet_253
INSERT INTO tags (label) VALUES (?)
-- snippet_254
INSERT INTO tags (label) VALUES (?)
-- snippet_255
INSERT INTO orders (buyer_id, status, total, note, placed_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)
-- snippet_256
SELECT EXISTS (SELECT * FROM orders WHERE orders.id = ?) AS anon_1
SELECT orders.id FROM orders WHERE orders.id = ?
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders WHERE orders.id = ?
-- snippet_257
SELECT EXISTS (SELECT orders.id FROM orders WHERE orders.id = ?) AS anon_1
-- snippet_258
SELECT ? AS anon_1 FROM DUAL WHERE EXISTS (SELECT 1 FROM orders WHERE orders.id = ?)
SELECT EXISTS (SELECT * FROM orders WHERE orders.id = ?) AS anon_1
-- snippet_259
SELECT order_lines.order_id AS order_lines_order_id, order_lines.id AS order_lines_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.order_id IN (?) ORDER BY order_lines.id
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at, customers_1.id AS id_1, customers_1.full_name, customers_1.email, customers_1.active, customers_1.created_at AS created_at_1, customers_1.updated_at AS updated_at_1 FROM orders LEFT OUTER JOIN customers AS customers_1 ON customers_1.id = orders.buyer_id WHERE orders.id = ?
-- snippet_260
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at, customers_1.id AS id_1, customers_1.full_name, customers_1.email, customers_1.active, customers_1.created_at AS created_at_1, customers_1.updated_at AS updated_at_1 FROM orders LEFT OUTER JOIN customers AS customers_1 ON customers_1.id = orders.buyer_id ORDER BY orders.id LIMIT ?
SELECT orders_1.id AS orders_1_id, tags.id AS tags_id, tags.label AS tags_label FROM orders AS orders_1 INNER JOIN order_tags AS order_tags_1 ON orders_1.id = order_tags_1.order_id INNER JOIN tags ON tags.id = order_tags_1.tag_id WHERE orders_1.id IN (?)
-- snippet_261
SELECT customers.id, customers.full_name, customers.email, customers.active, customers.created_at, customers.updated_at FROM customers
SELECT orders.buyer_id AS orders_buyer_id, orders.id AS orders_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at, customers_1.id AS customers_1_id, customers_1.full_name AS customers_1_full_name, customers_1.email AS customers_1_email, customers_1.active AS customers_1_active, customers_1.created_at AS customers_1_created_at, customers_1.updated_at AS customers_1_updated_at FROM orders LEFT OUTER JOIN customers AS customers_1 ON customers_1.id = orders.buyer_id WHERE orders.buyer_id IN (?)
-- snippet_262
SELECT customers.id, customers.full_name, customers.email, customers.active, customers.created_at, customers.updated_at FROM customers
SELECT order_lines.order_id AS order_lines_order_id, order_lines.id AS order_lines_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.order_id IN (?) ORDER BY order_lines.id
SELECT orders.buyer_id AS orders_buyer_id, orders.id AS orders_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at, customers_1.id AS customers_1_id, customers_1.full_name AS customers_1_full_name, customers_1.email AS customers_1_email, customers_1.active AS customers_1_active, customers_1.created_at AS customers_1_created_at, customers_1.updated_at AS customers_1_updated_at FROM orders LEFT OUTER JOIN customers AS customers_1 ON customers_1.id = orders.buyer_id WHERE orders.buyer_id IN (?)
-- snippet_263
SELECT customers.id, customers.full_name, customers.email, customers.active, customers.created_at, customers.updated_at, orders_1.id AS id_1, orders_1.buyer_id, orders_1.status, orders_1.total, orders_1.note, orders_1.placed_at, orders_1.created_at AS created_at_1, orders_1.updated_at AS updated_at_1, profiles_1.customer_id, profiles_1.motto FROM customers LEFT OUTER JOIN orders AS orders_1 ON customers.id = orders_1.buyer_id LEFT OUTER JOIN profiles AS profiles_1 ON customers.id = profiles_1.customer_id
SELECT order_lines.order_id AS order_lines_order_id, order_lines.id AS order_lines_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.order_id IN (?) ORDER BY order_lines.id
-- snippet_264
SELECT reviews.id, reviews.order_id, reviews.answer_to_id, reviews.stars, reviews.text, reviews.hidden, reviews.deleted_at, orders_1.id AS id_1, orders_1.buyer_id, orders_1.status, orders_1.total, orders_1.note, orders_1.placed_at, orders_1.created_at, orders_1.updated_at, reviews_1.id AS id_2, reviews_1.order_id AS order_id_1, reviews_1.answer_to_id AS answer_to_id_1, reviews_1.stars AS stars_1, reviews_1.text AS text_1, reviews_1.hidden AS hidden_1, reviews_1.deleted_at AS deleted_at_1 FROM reviews LEFT OUTER JOIN orders AS orders_1 ON orders_1.id = reviews.order_id LEFT OUTER JOIN reviews AS reviews_1 ON reviews_1.id = reviews.answer_to_id
-- snippet_265
SELECT reviews.answer_to_id AS reviews_answer_to_id, reviews.id AS reviews_id, reviews.order_id AS reviews_order_id, reviews.stars AS reviews_stars, reviews.text AS reviews_text, reviews.hidden AS reviews_hidden, reviews.deleted_at AS reviews_deleted_at FROM reviews WHERE reviews.answer_to_id IN (?)
SELECT reviews.id, reviews.order_id, reviews.answer_to_id, reviews.stars, reviews.text, reviews.hidden, reviews.deleted_at FROM reviews
-- snippet_266
SELECT reviews.id, reviews.order_id, reviews.answer_to_id, reviews.stars, reviews.text, reviews.hidden, reviews.deleted_at FROM reviews WHERE EXISTS (SELECT 1 FROM reviews AS reviews_1 WHERE reviews.id = reviews_1.answer_to_id)
-- snippet_267
SELECT profiles.customer_id, profiles.motto, customers_1.id, customers_1.full_name, customers_1.email, customers_1.active, customers_1.created_at, customers_1.updated_at FROM profiles INNER JOIN customers ON customers.id = profiles.customer_id LEFT OUTER JOIN customers AS customers_1 ON customers_1.id = profiles.customer_id WHERE customers.full_name = ?
-- snippet_268
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders WHERE EXISTS (SELECT 1 FROM reviews WHERE orders.id = reviews.order_id AND reviews.stars > ?)
-- snippet_269
SELECT customers.full_name, orders.id FROM customers FULL OUTER JOIN orders ON customers.id = orders.buyer_id
-- snippet_270
SELECT orders.id, row_number() OVER (PARTITION BY orders.buyer_id ORDER BY orders.placed_at DESC, orders.id) AS rn FROM orders
-- snippet_271
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders WHERE orders.placed_at = (SELECT max(orders.placed_at) AS max_1 FROM orders WHERE orders.buyer_id = ?)
-- snippet_272
SELECT customers.id, customers.full_name, customers.email, customers.active, customers.created_at, customers.updated_at, (SELECT count(orders.id) AS count_1 FROM orders WHERE orders.buyer_id = customers.id) AS n FROM customers
-- snippet_273
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders WHERE (orders.id, orders.buyer_id) IN ((?, ?))
-- snippet_274
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders WHERE orders.id = 1 ORDER BY orders.id desc
-- snippet_275
SELECT orders.id FROM orders WHERE orders.total != ? AND orders.note != ? AND orders.id <= ?
-- snippet_276
SELECT round(avg(orders.total), ?) AS a, min(orders.total) AS min_1, max(orders.total) AS max_1 FROM orders
-- snippet_277
SELECT round(CAST(avg(orders.total) AS DECIMAL), ?) AS round_1 FROM orders
-- snippet_278
SELECT orders.id, (orders.total * ?) / sum(orders.total) OVER () AS anon_1 FROM orders
-- snippet_279
SELECT payments.id, payments.order_id, payments.amount, payments.kind, payments.card_number FROM payments INNER JOIN orders ON orders.id = payments.order_id WHERE orders.id = ? AND payments.kind IN (?)
-- snippet_280
SELECT payments.id, payments.order_id, payments.amount, payments.kind FROM payments WHERE payments.kind = ?
-- snippet_281
SELECT bank_payments.id, payments.id AS id_1, payments.order_id, payments.amount, payments.kind, bank_payments.iban FROM payments INNER JOIN bank_payments ON payments.id = bank_payments.id INNER JOIN orders ON orders.id = payments.order_id
-- snippet_283
SELECT customers.id = orders.buyer_id AS customer FROM customers, orders
-- snippet_284
SELECT zz.q FROM zz
-- snippet_285
SELECT orders.id FROM orders WHERE NOT (orders.note <=> ?) AND MATCH (orders.note) AGAINST (? IN BOOLEAN MODE) AND (orders.note COLLATE x) = ?
-- snippet_286
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price, anon_1.orders_id AS anon_1_orders_id FROM (SELECT orders.id AS orders_id FROM orders WHERE orders.id > ? ORDER BY orders.id LIMIT ?) AS anon_1 INNER JOIN order_lines ON anon_1.orders_id = order_lines.order_id ORDER BY order_lines.id
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id > ? ORDER BY orders.id LIMIT ?
-- snippet_287
SELECT anon_1.bank_payments_id AS anon_1_bank_payments_id, anon_1.payments_id AS anon_1_payments_id, anon_1.payments_order_id AS anon_1_payments_order_id, anon_1.payments_amount AS anon_1_payments_amount, anon_1.payments_kind AS anon_1_payments_kind, anon_1.bank_payments_iban AS anon_1_bank_payments_iban FROM (SELECT payments.id AS payments_id, payments.order_id AS payments_order_id, payments.amount AS payments_amount, payments.kind AS payments_kind, payments.card_number AS payments_card_number, bank_payments.id AS bank_payments_id, bank_payments.iban AS bank_payments_iban FROM payments INNER JOIN bank_payments ON payments.id = bank_payments.id) AS anon_1
-- snippet_288
SELECT anon_1.max_1 FROM (SELECT max(orders.placed_at) AS max_1 FROM orders WHERE orders.buyer_id = ?) AS anon_1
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
-- links.append_after_add
INSERT INTO order_lines (order_id, sku, quantity, unit_price) VALUES (?, ?, ?, ?)
INSERT INTO orders (buyer_id, status, total, note, placed_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)
-- links.append_to_new
INSERT INTO order_lines (order_id, sku, quantity, unit_price) VALUES (?, ?, ?, ?)
INSERT INTO orders (buyer_id, status, total, note, placed_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)
-- links.append_to_stored
INSERT INTO order_lines (order_id, sku, quantity, unit_price) VALUES (?, ?, ?, ?)
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE ? = order_lines.order_id ORDER BY order_lines.id
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- links.children_not_added
SELECT tags.id AS tags_id, tags.label AS tags_label FROM tags WHERE tags.id = ?
-- links.extend_stored
INSERT INTO order_lines (order_id, sku, quantity, unit_price) VALUES (?, ?, ?, ?)
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE ? = order_lines.order_id ORDER BY order_lines.id
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- links.grandchildren
INSERT INTO customers (full_name, email, active, updated_at) VALUES (?, ?, ?, ?)
INSERT INTO order_lines (order_id, sku, quantity, unit_price) VALUES (?, ?, ?, ?)
INSERT INTO orders (buyer_id, status, total, note, placed_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)
-- links.in_constructor
INSERT INTO order_lines (order_id, sku, quantity, unit_price) VALUES (?, ?, ?, ?)
INSERT INTO orders (buyer_id, status, total, note, placed_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)
-- links.leave_order
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
UPDATE order_lines SET order_id=? WHERE order_lines.id = ?
-- links.move_in
INSERT INTO orders (buyer_id, status, total, note, placed_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
UPDATE order_lines SET order_id=? WHERE order_lines.id = ?
-- links.move_line
INSERT INTO orders (buyer_id, status, total, note, placed_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
UPDATE order_lines SET order_id=? WHERE order_lines.id = ?
-- links.names_of_lines
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE ? = order_lines.order_id ORDER BY order_lines.id
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- links.one_to_one
INSERT INTO customers (full_name, email, active, updated_at) VALUES (?, ?, ?, ?)
INSERT INTO profiles (customer_id, motto) VALUES (?, ?)
-- links.parent_attribute
INSERT INTO order_lines (order_id, sku, quantity, unit_price) VALUES (?, ?, ?, ?)
INSERT INTO orders (buyer_id, status, total, note, placed_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)
-- links.parent_from_database
INSERT INTO order_lines (order_id, sku, quantity, unit_price) VALUES (?, ?, ?, ?)
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- links.parent_in_constructor
INSERT INTO order_lines (order_id, sku, quantity, unit_price) VALUES (?, ?, ?, ?)
INSERT INTO orders (buyer_id, status, total, note, placed_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)
-- links.parent_of_nobody
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- links.replace_all
DELETE FROM order_tags WHERE order_tags.order_id = ? AND order_tags.tag_id = ?
INSERT INTO order_tags (order_id, tag_id) VALUES (?, ?)
INSERT INTO tags (label) VALUES (?)
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT tags.id AS tags_id, tags.label AS tags_label FROM tags, order_tags WHERE ? = order_tags.order_id AND tags.id = order_tags.tag_id
-- links.set_after_commit
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
UPDATE order_lines SET sku=? WHERE order_lines.id = ?
-- links.set_new_after_commit
INSERT INTO tags (label) VALUES (?)
SELECT tags.id AS tags_id FROM tags WHERE tags.id = ?
UPDATE tags SET label=? WHERE tags.id = ?
-- links.set_twice_after_commit
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
UPDATE order_lines SET sku=?, quantity=? WHERE order_lines.id = ?
-- links.tag_new
INSERT INTO order_tags (order_id, tag_id) VALUES (?, ?)
INSERT INTO orders (buyer_id, status, total, note, placed_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)
INSERT INTO tags (label) VALUES (?)
-- links.tag_with_stored
INSERT INTO order_tags (order_id, tag_id) VALUES (?, ?)
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT tags.id AS tags_id, tags.label AS tags_label FROM tags WHERE tags.id = ?
SELECT tags.id AS tags_id, tags.label AS tags_label FROM tags, order_tags WHERE ? = order_tags.order_id AND tags.id = order_tags.tag_id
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
