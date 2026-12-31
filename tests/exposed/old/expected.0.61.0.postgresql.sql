-- Old.batch
INSERT INTO stock (sku, checked_by) VALUES (?, ?)
-- Old.change
SELECT boxes.id, boxes."label", boxes.color, boxes.note FROM boxes WHERE boxes.id = ?
UPDATE boxes SET note=? WHERE id = ?
-- Old.delete
DELETE FROM boxes
-- Old.insert
INSERT INTO stock (checked_by, sku) VALUES (?, ?)
-- Old.insertAll
INSERT INTO stock (checked_by, amount, sku, shelf, "name") VALUES (?, ?, ?, ?, ?)
-- Old.insertId
INSERT INTO boxes ("label") VALUES (?)
-- Old.insertIgnore
INSERT INTO stock (checked_by, sku) VALUES (?, ?) ON CONFLICT DO NOTHING
-- Old.insertSome
INSERT INTO stock (checked_by, sku) VALUES (?, ?)
INSERT INTO stock (checked_by, sku, shelf) VALUES (?, ?, ?)
-- Old.new
INSERT INTO boxes ("label", color) VALUES (?, ?)
-- Old.newWithNote
INSERT INTO boxes (note, "label", color) VALUES (?, ?, ?)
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
