-- flushes.add_late
-- flushes.add_late b
-- flushes.add_late a
INSERT INTO tags (label) VALUES (?)
-- flushes.add_late a b
INSERT INTO tags (label) VALUES (?)
UPDATE tags SET label=? WHERE tags.id = ?
-- flushes.add_more
INSERT INTO orders (buyer_id, status, total, note, placed_at, updated_at) VALUES (?, ?, ?, ?, now(), ?)
-- flushes.add_more b
INSERT INTO orders (buyer_id, status, total, note, placed_at, updated_at) VALUES (?, ?, ?, ?, now(), ?)
-- flushes.add_more a
INSERT INTO orders (buyer_id, status, total, note, placed_at, updated_at) VALUES (?, ?, ?, ?, now(), ?)
-- flushes.add_more a b
INSERT INTO orders (buyer_id, status, total, note, placed_at, updated_at) VALUES (?, ?, ?, ?, now(), ?)
-- flushes.add_or_query
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- flushes.add_or_query a
INSERT INTO tags (label) VALUES (?)
-- flushes.add_then_change
INSERT INTO tags (label) VALUES (?)
-- flushes.add_then_change a
INSERT INTO tags (label) VALUES (?)
UPDATE tags SET label=? WHERE tags.id = ?
-- flushes.add_then_query
-- flushes.add_then_query b
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- flushes.add_then_query a
INSERT INTO tags (label) VALUES (?)
-- flushes.add_then_query a b
INSERT INTO tags (label) VALUES (?)
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- flushes.add_then_rollback
INSERT INTO tags (label) VALUES (?)
-- flushes.add_then_rollback a
-- flushes.change_after_branch
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.change_after_branch a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT count(tags.id) AS count_1 FROM tags
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.change_after_close
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.change_after_close a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- flushes.change_after_commit
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.change_after_commit a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.change_again
INSERT INTO tags (label) VALUES (?)
UPDATE tags SET label=? WHERE tags.id = ?
-- flushes.change_again a
SELECT tags.id AS tags_id, tags.label AS tags_label FROM tags WHERE tags.id = ?
UPDATE tags SET label=? WHERE tags.id = ?
SELECT tags.id AS tags_id FROM tags WHERE tags.id = ?
UPDATE tags SET label=? WHERE tags.id = ?
-- flushes.change_and_call
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.change_and_call a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
SELECT count(tags.id) AS count_1 FROM tags
-- flushes.change_before_branch
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.change_before_branch a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
SELECT count(tags.id) AS count_1 FROM tags
-- flushes.change_one_of_two
INSERT INTO orders (buyer_id, status, total, note, placed_at, updated_at) VALUES (?, ?, ?, ?, ?, ?)
-- flushes.change_one_of_two a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.change_or_query
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT count(tags.id) AS count_1 FROM tags
-- flushes.change_or_query a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.change_same_twice
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.change_same_twice a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.change_then_close
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.change_then_close a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- flushes.change_then_delete
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
UPDATE order_lines SET sku=? WHERE order_lines.id = ?
-- flushes.change_then_delete b
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
DELETE FROM order_lines WHERE order_lines.id = ?
-- flushes.change_then_delete a
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
UPDATE order_lines SET sku=? WHERE order_lines.id = ?
SELECT count(tags.id) AS count_1 FROM tags
-- flushes.change_then_delete a b
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
UPDATE order_lines SET sku=? WHERE order_lines.id = ?
SELECT count(tags.id) AS count_1 FROM tags
DELETE FROM order_lines WHERE order_lines.id = ?
-- flushes.change_then_query
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- flushes.change_then_query b
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT count(tags.id) AS count_1 FROM tags
-- flushes.change_then_query a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.change_then_query a b
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
SELECT count(tags.id) AS count_1 FROM tags
-- flushes.change_then_rollback
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.change_then_rollback a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- flushes.change_twice
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET buyer_id=?, note=?, updated_at=now() WHERE orders.id = ?
-- flushes.change_twice b
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET buyer_id=?, note=?, updated_at=now() WHERE orders.id = ?
SELECT count(tags.id) AS count_1 FROM tags
-- flushes.change_twice a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
SELECT count(tags.id) AS count_1 FROM tags
UPDATE orders SET buyer_id=?, updated_at=now() WHERE orders.id = ?
-- flushes.change_twice a b
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
SELECT count(tags.id) AS count_1 FROM tags
UPDATE orders SET buyer_id=?, updated_at=now() WHERE orders.id = ?
SELECT count(tags.id) AS count_1 FROM tags
-- flushes.change_without_autoflush
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.change_without_autoflush a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT count(tags.id) AS count_1 FROM tags
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.children_after_flush
INSERT INTO orders (buyer_id, status, total, note, placed_at, updated_at) VALUES (?, ?, ?, ?, now(), ?)
INSERT INTO tags (label) VALUES (?)
INSERT INTO order_tags (order_id, tag_id) VALUES (?, ?)
-- flushes.children_after_flush a
INSERT INTO orders (buyer_id, status, total, note, placed_at, updated_at) VALUES (?, ?, ?, ?, now(), ?)
SELECT tags.id AS tags_id, tags.label AS tags_label FROM tags, order_tags WHERE ? = order_tags.order_id AND tags.id = order_tags.tag_id
INSERT INTO tags (label) VALUES (?)
INSERT INTO order_tags (order_id, tag_id) VALUES (?, ?)
-- flushes.children_of_new
-- flushes.children_of_new b
INSERT INTO orders (buyer_id, status, total, note, placed_at, updated_at) VALUES (?, ?, ?, ?, now(), ?)
-- flushes.children_of_new a
-- flushes.children_of_new a b
INSERT INTO orders (buyer_id, status, total, note, placed_at, updated_at) VALUES (?, ?, ?, ?, now(), ?)
INSERT INTO order_lines (order_id, sku, quantity, unit_price) VALUES (?, ?, ?, ?)
-- flushes.count_tags
SELECT count(tags.id) AS count_1 FROM tags
-- flushes.delete_or_query
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
SELECT count(tags.id) AS count_1 FROM tags
-- flushes.delete_or_query a
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
DELETE FROM order_lines WHERE order_lines.id = ?
-- flushes.delete_then_keep
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
DELETE FROM order_lines WHERE order_lines.id = ?
-- flushes.delete_then_keep a
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
-- flushes.delete_then_query
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
-- flushes.delete_then_query b
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
SELECT count(tags.id) AS count_1 FROM tags
-- flushes.delete_then_query a
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
DELETE FROM order_lines WHERE order_lines.id = ?
-- flushes.delete_then_query a b
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
DELETE FROM order_lines WHERE order_lines.id = ?
SELECT count(tags.id) AS count_1 FROM tags
-- flushes.explicit_flush
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- flushes.explicit_flush b
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- flushes.explicit_flush a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.explicit_flush a b
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.find_or_make
-- flushes.find_or_make b
INSERT INTO tags (label) VALUES (?)
-- flushes.find_or_make a
SELECT tags.id AS tags_id, tags.label AS tags_label FROM tags WHERE tags.id = ?
UPDATE tags SET label=? WHERE tags.id = ?
-- flushes.find_or_make a b
SELECT tags.id AS tags_id, tags.label AS tags_label FROM tags WHERE tags.id = ?
UPDATE tags SET label=? WHERE tags.id = ?
-- flushes.flush_one
INSERT INTO tags (label) VALUES (?)
INSERT INTO tags (label) VALUES (?)
-- flushes.flush_one a
INSERT INTO tags (label) VALUES (?)
-- flushes.in_context_manager
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- flushes.in_context_manager a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.in_lock
-- flushes.in_lock a
SELECT tags.id AS tags_id, tags.label AS tags_label FROM tags WHERE tags.id = ?
-- flushes.in_loop
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders
SELECT count(tags.id) AS count_1 FROM tags
-- flushes.in_loop a
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.in_savepoint
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.in_savepoint a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
SAVEPOINT sa_savepoint_1
UPDATE orders SET buyer_id=?, updated_at=now() WHERE orders.id = ?
RELEASE SAVEPOINT sa_savepoint_1
-- flushes.in_transaction
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- flushes.in_transaction a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.lazy_between_changes
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
UPDATE order_lines SET sku=?, quantity=? WHERE order_lines.id = ?
-- flushes.lazy_between_changes a
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
UPDATE order_lines SET sku=? WHERE order_lines.id = ?
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE order_lines SET quantity=? WHERE order_lines.id = ?
-- flushes.leave_a_round
INSERT INTO tags (label) VALUES (?)
INSERT INTO tags (label) VALUES (?)
-- flushes.leave_a_round b
SELECT tags.id FROM tags WHERE tags.label = ?
-- flushes.leave_a_round a
-- flushes.leave_a_round a b
-- flushes.leave_an_inner_round
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders
SELECT tags.id FROM tags WHERE tags.label = ?
SELECT tags.id FROM tags WHERE tags.label = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.leave_an_inner_round b
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.leave_an_inner_round a
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.leave_an_inner_round a b
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.list_after_commit
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE ? = order_lines.order_id ORDER BY order_lines.id
-- flushes.list_after_commit a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE ? = order_lines.order_id ORDER BY order_lines.id
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE ? = order_lines.order_id ORDER BY order_lines.id
-- flushes.nested
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- flushes.nested c
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT count(tags.id) AS count_1 FROM tags
-- flushes.nested b
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- flushes.nested b c
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT count(tags.id) AS count_1 FROM tags
-- flushes.nested a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET buyer_id=?, note=?, updated_at=now() WHERE orders.id = ?
-- flushes.nested a c
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET buyer_id=?, note=?, updated_at=now() WHERE orders.id = ?
-- flushes.nested a b
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
SELECT count(tags.id) AS count_1 FROM tags
-- flushes.nested a b c
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
SELECT count(tags.id) AS count_1 FROM tags
-- flushes.never_written
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- flushes.never_written a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- flushes.new_after_rollback
INSERT INTO tags (label) VALUES (?)
UPDATE tags SET label=? WHERE tags.id = ?
-- flushes.new_after_rollback a
INSERT INTO tags (label) VALUES (?)
-- flushes.parent_after_commit
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- flushes.parent_after_commit a
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- flushes.property_after_commit
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
UPDATE order_lines SET sku=? WHERE order_lines.id = ?
-- flushes.property_after_commit a
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
UPDATE order_lines SET sku=? WHERE order_lines.id = ?
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
-- flushes.query_in_loop
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
-- flushes.query_in_loop b
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
SELECT count(tags.id) AS count_1 FROM tags
-- flushes.query_in_loop a
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
UPDATE order_lines SET sku=? WHERE order_lines.id = ?
-- flushes.query_in_loop a b
SELECT orders.id, orders.buyer_id, orders.status, orders.total, orders.note, orders.placed_at, orders.created_at, orders.updated_at FROM orders
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
UPDATE order_lines SET sku=? WHERE order_lines.id = ?
SELECT count(tags.id) AS count_1 FROM tags
-- flushes.query_or_change
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.query_or_change a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT count(tags.id) AS count_1 FROM tags
-- flushes.read_after_commit
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- flushes.read_after_commit a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- flushes.read_after_rollback
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- flushes.read_after_rollback a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- flushes.read_in_each_branch
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE ? = order_lines.order_id ORDER BY order_lines.id
-- flushes.read_in_each_branch b
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE ? = order_lines.order_id ORDER BY order_lines.id
-- flushes.read_in_each_branch a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE ? = order_lines.order_id ORDER BY order_lines.id
-- flushes.read_in_each_branch a b
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE ? = order_lines.order_id ORDER BY order_lines.id
-- flushes.read_in_one_branch
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- flushes.read_in_one_branch b
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at FROM customers WHERE customers.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.read_in_one_branch a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at FROM customers WHERE customers.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.read_in_one_branch a b
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT customers.id AS customers_id, customers.full_name AS customers_full_name, customers.email AS customers_email, customers.active AS customers_active, customers.created_at AS customers_created_at, customers.updated_at AS customers_updated_at FROM customers WHERE customers.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.read_of_one_of_two
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE ? = order_lines.order_id ORDER BY order_lines.id
-- flushes.read_of_one_of_two b
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE ? = order_lines.order_id ORDER BY order_lines.id
-- flushes.read_of_one_of_two a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE ? = order_lines.order_id ORDER BY order_lines.id
-- flushes.read_of_one_of_two a b
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE ? = order_lines.order_id ORDER BY order_lines.id
-- flushes.read_twice_after_commit
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- flushes.read_twice_after_commit a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- flushes.refresh_between_changes
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
UPDATE order_lines SET sku=?, quantity=? WHERE order_lines.id = ?
-- flushes.refresh_between_changes a
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
SELECT order_lines.id, order_lines.order_id, order_lines.sku, order_lines.quantity, order_lines.unit_price FROM order_lines WHERE order_lines.id = ?
UPDATE order_lines SET quantity=? WHERE order_lines.id = ?
-- flushes.return_before_query
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
SELECT count(tags.id) AS count_1 FROM tags
-- flushes.return_before_query b
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- flushes.return_before_query a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
SELECT count(tags.id) AS count_1 FROM tags
-- flushes.return_before_query a b
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.return_early
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.return_early b
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
-- flushes.return_early a
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
-- flushes.return_early a b
SELECT orders.id AS orders_id, orders.buyer_id AS orders_buyer_id, orders.status AS orders_status, orders.total AS orders_total, orders.note AS orders_note, orders.placed_at AS orders_placed_at, orders.created_at AS orders_created_at, orders.updated_at AS orders_updated_at FROM orders WHERE orders.id = ?
UPDATE orders SET note=?, updated_at=now() WHERE orders.id = ?
SELECT count(tags.id) AS count_1 FROM tags
-- flushes.text_between_changes
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
UPDATE order_lines SET sku=?, quantity=? WHERE order_lines.id = ?
-- flushes.text_between_changes a
SELECT order_lines.id AS order_lines_id, order_lines.order_id AS order_lines_order_id, order_lines.sku AS order_lines_sku, order_lines.quantity AS order_lines_quantity, order_lines.unit_price AS order_lines_unit_price FROM order_lines WHERE order_lines.id = ?
SELECT 1
SELECT tags.id FROM tags
UPDATE order_lines SET sku=?, quantity=? WHERE order_lines.id = ?
-- keywords.as_dataclass
INSERT INTO bins (label) VALUES (?)
-- keywords.as_dataclass_wrong
TypeError: __init__() got an unexpected keyword argument 'colour'
-- keywords.constant
INSERT INTO shelves (`Room`, colour) VALUES (?, ?)
-- keywords.from_mixin
INSERT INTO shelves (`Room`, colour) VALUES (?, ?)
-- keywords.handed_on
INSERT INTO crates (label) VALUES (?)
-- keywords.handed_on_wrong
TypeError: 'note' is an invalid keyword argument for Crate
-- keywords.one_way
TypeError: 'name' is an invalid keyword argument for Tag
-- keywords.one_way a
INSERT INTO tags (label) VALUES (?)
-- keywords.own_constructor
INSERT INTO boxes (label, shelf_id) VALUES (?, ?)
-- keywords.plain_of_mixin
INSERT INTO shelves (`Room`, colour) VALUES (?, ?)
-- keywords.right
INSERT INTO shelves (`Room`, colour) VALUES (?, ?)
-- keywords.set_later
INSERT INTO tags (label) VALUES (?)
-- keywords.with_hybrid
INSERT INTO shelves (`Room`, colour) VALUES (?, ?)
-- keywords.with_method
INSERT INTO shelves (`Room`, colour) VALUES (?, ?)
-- keywords.with_property
INSERT INTO shelves (`Room`, colour) VALUES (?, ?)
-- keywords.with_synonym
INSERT INTO shelves (`Room`, colour) VALUES (?, ?)
-- keywords.wrong_and_right
TypeError: 'colour' is an invalid keyword argument for Tag
-- keywords.wrong_case
TypeError: 'room' is an invalid keyword argument for Shelf
