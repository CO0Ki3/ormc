-- Old.batch
INSERT INTO stock (amount, checked_by, "name", sku, "zone") VALUES (?, ?, ?, ?, 'a')
-- Old.change
SELECT boxes.id, boxes."label", boxes.color, boxes.note FROM boxes WHERE boxes.id = ?
UPDATE boxes SET note=? WHERE id = ?
-- Old.delete
DELETE FROM boxes
-- Old.insert
INSERT INTO stock (sku, "name", amount, checked_by, "zone", shelf) VALUES (?, ?, ?, ?, 'a', ?)
-- Old.insertAll
INSERT INTO stock (amount, sku, shelf, "name", checked_by, "zone") VALUES (?, ?, ?, ?, ?, 'a')
-- Old.insertId
INSERT INTO boxes ("label", color, note) VALUES (?, ?, ?)
-- Old.insertIgnore
INSERT INTO stock (sku, "name", amount, checked_by, "zone", shelf) VALUES (?, ?, ?, ?, 'a', ?) ON CONFLICT DO NOTHING
-- Old.insertSome
INSERT INTO stock (sku, "name", amount, checked_by, "zone", shelf) VALUES (?, ?, ?, ?, 'a', ?)
INSERT INTO stock (sku, shelf, "name", amount, checked_by, "zone") VALUES (?, ?, ?, ?, ?, 'a')
-- Old.new
INSERT INTO boxes (color, "label") VALUES (?, ?)
-- Old.newWithNote
INSERT INTO boxes (color, "label", note) VALUES (?, ?, ?)
-- Old.update
UPDATE stock SET amount=?, shelf=? WHERE stock.sku = ?
-- Reads.all
SELECT stock.sku, stock."name", stock.amount, stock.shelf, stock.checked_by, stock."zone" FROM stock
-- Reads.count
SELECT COUNT(*) FROM stock WHERE stock.amount = ?
-- Reads.filtered
SELECT stock.sku, stock."name", stock.amount, stock.shelf, stock.checked_by, stock."zone" FROM stock WHERE stock.sku = ?
-- Reads.more
SELECT stock.sku FROM stock
SELECT stock.sku FROM stock WHERE stock.shelf = ?
-- Reads.nullsLast
SELECT stock.sku FROM stock ORDER BY stock.shelf ASC NULLS LAST
-- Reads.plusText
SELECT CONCAT(stock."name", 'b') FROM stock
-- Reads.sliced
SELECT stock.sku FROM stock WHERE stock.amount = ?
-- Reads.some
SELECT stock.sku, stock."name" FROM stock
