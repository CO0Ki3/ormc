-- Shapes.AssociationCount
SELECT count(*) FROM `order_lines` WHERE quantity > ? AND `order_lines`.`order_id` = ?
-- Shapes.AssociationFind
SELECT `tags`.`code`,`tags`.`label` FROM `tags` JOIN `order_tags` ON `order_tags`.`tag_code` = `tags`.`code` AND `order_tags`.`order_id` = ?
-- Shapes.Count
SELECT count(*) FROM `orders` WHERE status = ? AND `orders`.`deleted_at` IS NULL
-- Shapes.CountColumn
SELECT COUNT(`customer_id`) FROM `orders` WHERE `orders`.`deleted_at` IS NULL
-- Shapes.CountDistinct
SELECT COUNT(DISTINCT(`customer_id`)) FROM `orders` WHERE `orders`.`deleted_at` IS NULL
-- Shapes.CountGroups
SELECT count(*) FROM `orders` WHERE `orders`.`deleted_at` IS NULL GROUP BY `status`
-- Shapes.CountOfPreload
SELECT count(*) FROM `orders` WHERE `orders`.`deleted_at` IS NULL LIMIT ?
-- Shapes.CountThenFind
SELECT * FROM `orders` WHERE status = ? AND `orders`.`deleted_at` IS NULL ORDER BY id LIMIT ?
SELECT count(*) FROM `orders` WHERE status = ? AND `orders`.`deleted_at` IS NULL
-- Shapes.Distinct
SELECT DISTINCT `status`,`total` FROM `orders` WHERE `orders`.`deleted_at` IS NULL ORDER BY status
-- Shapes.Exists
SELECT count(*) > 0 FROM `orders` WHERE total > ? AND `orders`.`deleted_at` IS NULL
-- Shapes.Find
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL
-- Shapes.FindByKeys
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL
SELECT * FROM `orders` WHERE `orders`.`id` = ? AND `orders`.`deleted_at` IS NULL
SELECT * FROM `orders` WHERE `orders`.`id` IN (?,?) AND `orders`.`deleted_at` IS NULL
-- Shapes.FindInline
SELECT * FROM `orders` WHERE (status = ? AND total > ?) AND `orders`.`deleted_at` IS NULL
-- Shapes.FindInlineStruct
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL
SELECT * FROM `orders` WHERE `orders`.`status` = ? AND `orders`.`deleted_at` IS NULL
-- Shapes.FindMaps
SELECT * FROM `orders`
-- Shapes.FindOne
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL LIMIT ?
-- Shapes.FindOtherTable
SELECT * FROM `product_reviews`
-- Shapes.FindPart
SELECT `orders`.`id`,`orders`.`total` FROM `orders` WHERE `orders`.`deleted_at` IS NULL
-- Shapes.First
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL ORDER BY `orders`.`id` LIMIT ?
-- Shapes.FirstByID
SELECT * FROM `orders` WHERE `orders`.`id` = ? AND `orders`.`deleted_at` IS NULL ORDER BY `orders`.`id` LIMIT ?
-- Shapes.FirstByText
SELECT * FROM `orders` WHERE id = ? AND `orders`.`deleted_at` IS NULL ORDER BY `orders`.`id` LIMIT ?
-- Shapes.FirstByTextKey
SELECT * FROM `tags` WHERE code = ? ORDER BY `tags`.`code` LIMIT ?
-- Shapes.FirstOfFilled
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL AND `orders`.`id` = ? ORDER BY `orders`.`id` LIMIT ?
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL ORDER BY `orders`.`id` LIMIT ?
-- Shapes.FirstOrdered
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL ORDER BY total DESC,`orders`.`id` LIMIT ?
-- Shapes.FirstWithoutKey
SELECT `orders`.`id`,`orders`.`total` FROM `orders` WHERE `orders`.`deleted_at` IS NULL ORDER BY `orders`.`id` LIMIT ?
-- Shapes.ForUpdate
SELECT * FROM `orders` WHERE `orders`.`id` = ? AND `orders`.`deleted_at` IS NULL ORDER BY `orders`.`id` LIMIT ? FOR UPDATE
-- Shapes.ForUpdateSkipLocked
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL LIMIT ? FOR UPDATE SKIP LOCKED
-- Shapes.GenericFind
SELECT * FROM `orders` WHERE status = ? AND `orders`.`deleted_at` IS NULL ORDER BY id
-- Shapes.GenericFirst
SELECT * FROM `orders` WHERE id = ? AND `orders`.`deleted_at` IS NULL ORDER BY `orders`.`id` LIMIT ?
-- Shapes.GenericHelper
SELECT * FROM `customers` WHERE id = ? AND `customers`.`deleted_at` IS NULL ORDER BY `customers`.`id` LIMIT ?
-- Shapes.GenericReuse
SELECT * FROM `orders` WHERE total > ? AND status = ? AND `orders`.`deleted_at` IS NULL
-- Shapes.GroupBy
SELECT status, count(*) as count FROM `orders` WHERE `orders`.`deleted_at` IS NULL GROUP BY `status` HAVING count(*) > ? ORDER BY count DESC
-- Shapes.InBatches
SELECT * FROM `orders` WHERE total > ? AND `orders`.`deleted_at` IS NULL ORDER BY `orders`.`id` LIMIT ?
SELECT * FROM `orders` WHERE total > ? AND `orders`.`id` > ? AND `orders`.`deleted_at` IS NULL ORDER BY `orders`.`id` LIMIT ?
-- Shapes.JoinAssociation
SELECT `orders`.`id`,`orders`.`created_at`,`orders`.`updated_at`,`orders`.`deleted_at`,`orders`.`customer_id`,`orders`.`status`,`orders`.`total`,`orders`.`placed_at`,`orders`.`remark`,`Customer`.`id` AS `Customer__id`,`Customer`.`created_at` AS `Customer__created_at`,`Customer`.`updated_at` AS `Customer__updated_at`,`Customer`.`deleted_at` AS `Customer__deleted_at`,`Customer`.`name` AS `Customer__name`,`Customer`.`email` AS `Customer__email`,`Customer`.`phone` AS `Customer__phone`,`Customer`.`active` AS `Customer__active`,`Customer`.`address_city` AS `Customer__address_city`,`Customer`.`address_zip_code` AS `Customer__address_zip_code` FROM `orders` LEFT JOIN `customers` `Customer` ON `orders`.`customer_id` = `Customer`.`id` AND `Customer`.`deleted_at` IS NULL WHERE `orders`.`deleted_at` IS NULL
-- Shapes.JoinAssociationCondition
SELECT `orders`.`id`,`orders`.`created_at`,`orders`.`updated_at`,`orders`.`deleted_at`,`orders`.`customer_id`,`orders`.`status`,`orders`.`total`,`orders`.`placed_at`,`orders`.`remark`,`Customer`.`id` AS `Customer__id`,`Customer`.`created_at` AS `Customer__created_at`,`Customer`.`updated_at` AS `Customer__updated_at`,`Customer`.`deleted_at` AS `Customer__deleted_at`,`Customer`.`name` AS `Customer__name`,`Customer`.`email` AS `Customer__email`,`Customer`.`phone` AS `Customer__phone`,`Customer`.`active` AS `Customer__active`,`Customer`.`address_city` AS `Customer__address_city`,`Customer`.`address_zip_code` AS `Customer__address_zip_code` FROM `orders` LEFT JOIN `customers` `Customer` ON `orders`.`customer_id` = `Customer`.`id` AND (`Customer`.`deleted_at` IS NULL AND `Customer`.`active` = ?) WHERE Customer.name = ? AND `orders`.`deleted_at` IS NULL
-- Shapes.JoinFirst
SELECT `orders`.`id`,`orders`.`created_at`,`orders`.`updated_at`,`orders`.`deleted_at`,`orders`.`customer_id`,`orders`.`status`,`orders`.`total`,`orders`.`placed_at`,`orders`.`remark` FROM `orders` JOIN customers ON customers.id = orders.customer_id WHERE `orders`.`deleted_at` IS NULL ORDER BY `orders`.`id` LIMIT ?
-- Shapes.JoinInner
SELECT `customers`.`id`,`customers`.`created_at`,`customers`.`updated_at`,`customers`.`deleted_at`,`customers`.`name`,`customers`.`email`,`customers`.`phone`,`customers`.`active`,`customers`.`address_city`,`customers`.`address_zip_code`,`Profile`.`customer_id` AS `Profile__customer_id`,`Profile`.`motto` AS `Profile__motto` FROM `customers` INNER JOIN `profiles` `Profile` ON `customers`.`id` = `Profile`.`customer_id` WHERE `customers`.`deleted_at` IS NULL
-- Shapes.JoinSelect
SELECT o.id, o.total FROM orders o JOIN customers c ON c.id = o.customer_id WHERE c.active = ? ORDER BY o.id desc
-- Shapes.JoinText
SELECT `orders`.`id`,`orders`.`created_at`,`orders`.`updated_at`,`orders`.`deleted_at`,`orders`.`customer_id`,`orders`.`status`,`orders`.`total`,`orders`.`placed_at`,`orders`.`remark` FROM `orders` LEFT JOIN customers c ON c.id = orders.customer_id AND c.active = ? WHERE c.email = ? AND `orders`.`deleted_at` IS NULL
-- Shapes.Last
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL ORDER BY `orders`.`id` DESC LIMIT ?
-- Shapes.LimitCancelled
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL 
-- Shapes.LimitOffset
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL LIMIT ? OFFSET ?
-- Shapes.OffsetOnly
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL OFFSET ?
-- Shapes.Omit
SELECT `orders`.`id`,`orders`.`created_at`,`orders`.`updated_at`,`orders`.`deleted_at`,`orders`.`customer_id`,`orders`.`status`,`orders`.`placed_at` FROM `orders` WHERE `orders`.`deleted_at` IS NULL
-- Shapes.OrderByColumn
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL ORDER BY `total` DESC,id
-- Shapes.Pluck
SELECT `email` FROM `customers` WHERE active = ? AND `customers`.`deleted_at` IS NULL
-- Shapes.PluckDistinct
SELECT DISTINCT `status` FROM `orders` WHERE `orders`.`deleted_at` IS NULL
-- Shapes.Preload
SELECT * FROM `customers` WHERE `customers`.`deleted_at` IS NULL
SELECT * FROM `orders` WHERE `orders`.`customer_id` = ? AND `orders`.`deleted_at` IS NULL
-- Shapes.PreloadAll
SELECT * FROM `customers` WHERE `customers`.`id` = ? AND `customers`.`deleted_at` IS NULL
SELECT * FROM `order_lines` WHERE `order_lines`.`order_id` = ?
SELECT * FROM `order_tags` WHERE `order_tags`.`order_id` = ?
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL
SELECT * FROM `tags` WHERE `tags`.`code` = ?
-- Shapes.PreloadCondition
SELECT * FROM `customers` WHERE `customers`.`deleted_at` IS NULL
SELECT * FROM `orders` WHERE `orders`.`customer_id` = ? AND status = ? AND `orders`.`deleted_at` IS NULL
-- Shapes.PreloadFunction
SELECT * FROM `customers` WHERE `customers`.`deleted_at` IS NULL
SELECT `id`,`customer_id` FROM `orders` WHERE `orders`.`customer_id` = ? AND `orders`.`deleted_at` IS NULL ORDER BY orders.total DESC
-- Shapes.PreloadManyToMany
SELECT * FROM `customers` WHERE `customers`.`id` = ? AND `customers`.`deleted_at` IS NULL
SELECT * FROM `order_tags` WHERE `order_tags`.`order_id` = ?
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL ORDER BY `orders`.`id` LIMIT ?
SELECT * FROM `tags` WHERE `tags`.`code` = ?
-- Shapes.PreloadNested
SELECT * FROM `customers` WHERE `customers`.`deleted_at` IS NULL
SELECT * FROM `order_lines` WHERE `order_lines`.`order_id` = ?
SELECT * FROM `orders` WHERE `orders`.`customer_id` = ? AND `orders`.`deleted_at` IS NULL
SELECT * FROM `profiles` WHERE `profiles`.`customer_id` = ?
-- Shapes.Raw
SELECT id, total FROM orders WHERE status = ? AND id IN (?,?)
-- Shapes.RawNamed
SELECT id, total FROM orders WHERE total > ? AND total < ?
-- Shapes.ReuseContext
SELECT * FROM `orders` WHERE total > ? AND status = ? AND `orders`.`deleted_at` IS NULL
-- Shapes.ReuseFilled
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL ORDER BY `orders`.`id` LIMIT ?
SELECT * FROM `orders` WHERE status = ? AND `orders`.`deleted_at` IS NULL AND `orders`.`id` = ? ORDER BY `orders`.`id` LIMIT ?
SELECT * FROM `orders` WHERE status = ? AND `orders`.`deleted_at` IS NULL ORDER BY `orders`.`id` LIMIT ?
-- Shapes.ReuseLeaks
SELECT * FROM `orders` WHERE total > ? AND status = ? AND `orders`.`deleted_at` IS NULL
SELECT * FROM `orders` WHERE total > ? AND status = ? AND `orders`.`deleted_at` IS NULL AND status = ?
-- Shapes.ReuseSession
SELECT * FROM `orders` WHERE total > ? AND status = ? AND `orders`.`deleted_at` IS NULL
-- Shapes.Row
SELECT sum(total) FROM `orders`
-- Shapes.Rows
SELECT * FROM `orders` WHERE status = ? AND `orders`.`deleted_at` IS NULL
-- Shapes.SelectArguments
SELECT id, COALESCE(total, ?) AS total FROM `orders` WHERE `orders`.`deleted_at` IS NULL
-- Shapes.SelectList
SELECT `id`,`status` FROM `orders` WHERE `orders`.`deleted_at` IS NULL
-- Shapes.SelectNames
SELECT `id`,`status`,`remark` FROM `orders` WHERE `orders`.`deleted_at` IS NULL
-- Shapes.SelectText
SELECT id, total FROM `orders` WHERE `orders`.`deleted_at` IS NULL
-- Shapes.SessionNew
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL
-- Shapes.Table
SELECT `id`,`total` FROM `orders` WHERE total > ?
-- Shapes.TableAlias
SELECT * FROM orders AS o WHERE o.total > ? AND `o`.`deleted_at` IS NULL
-- Shapes.TableSubquery
SELECT count(*) FROM (SELECT `customer_id` FROM `orders` WHERE `orders`.`deleted_at` IS NULL GROUP BY `customer_id`) AS t
-- Shapes.Take
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL LIMIT ?
-- Shapes.Unscoped
SELECT * FROM `orders` WHERE deleted_at IS NOT NULL
-- Shapes.WhereAndOr
SELECT * FROM `orders` WHERE (status = ? AND total > 1 OR (`orders`.`customer_id` = ? AND `orders`.`status` = ?)) AND `orders`.`deleted_at` IS NULL
-- Shapes.WhereClause
SELECT * FROM `orders` WHERE `status` = ? AND `id` IN (?,?) AND `orders`.`deleted_at` IS NULL
-- Shapes.WhereColumnOnly
SELECT * FROM `orders` WHERE `status` = ? AND `customer_id` IN (?,?) AND `orders`.`deleted_at` IS NULL
-- Shapes.WhereGroup
SELECT * FROM `orders` WHERE (status = ? OR status = ?) AND total > ? AND `orders`.`deleted_at` IS NULL
-- Shapes.WhereMap
SELECT * FROM `orders` WHERE (`orders`.`customer_id` IN (?,?) AND `orders`.`placed_at` IS NULL AND `orders`.`status` = ?) AND `orders`.`deleted_at` IS NULL
-- Shapes.WhereNamed
SELECT * FROM `customers` WHERE (name = ? OR email = ?) AND `customers`.`deleted_at` IS NULL
-- Shapes.WhereNot
SELECT * FROM `orders` WHERE NOT status = ? AND `orders`.`total` NOT IN (?,?) AND `orders`.`deleted_at` IS NULL
-- Shapes.WhereNull
SELECT * FROM `orders` WHERE placed_at IS NULL AND remark = ? AND `orders`.`deleted_at` IS NULL
-- Shapes.WhereNumber
SELECT * FROM `orders` WHERE `orders`.`id` = ? AND `orders`.`deleted_at` IS NULL
-- Shapes.WhereOr
SELECT * FROM `orders` WHERE (status = ? OR status = ?) AND `orders`.`deleted_at` IS NULL
-- Shapes.WhereOrInText
SELECT * FROM `orders` WHERE (status = ? OR total > ?) AND customer_id = ? AND `orders`.`deleted_at` IS NULL
-- Shapes.WhereStructFields
SELECT * FROM `orders` WHERE (`orders`.`status` = ? AND `orders`.`total` = ?) AND `orders`.`deleted_at` IS NULL
-- Shapes.WhereSubquery
SELECT * FROM `orders` WHERE customer_id IN (SELECT `id` FROM `customers` WHERE active = ? AND `customers`.`deleted_at` IS NULL) AND `orders`.`deleted_at` IS NULL
-- Shapes.WhereTuples
SELECT * FROM `order_lines` WHERE (order_id, sku) IN ((?,?),(?,?))
-- Shapes.WhereTwice
SELECT * FROM `orders` WHERE status = ? AND total > ? AND `orders`.`deleted_at` IS NULL
-- Search.AnyLimit
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL 
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL LIMIT ?
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL LIMIT ? OFFSET ?
-- Search.ByHelpers
SELECT * FROM `orders` WHERE (orders.remark LIKE ? OR orders.status LIKE ?) AND `orders`.`deleted_at` IS NULL ORDER BY orders.id
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL ORDER BY orders.id
SELECT * FROM `orders` WHERE orders.status = ? AND (orders.remark LIKE ? OR orders.status LIKE ?) AND `orders`.`deleted_at` IS NULL ORDER BY orders.id
SELECT * FROM `orders` WHERE orders.status = ? AND `orders`.`deleted_at` IS NULL ORDER BY orders.id
-- Search.ByIDs
SELECT * FROM `orders` WHERE id IN (?) AND `orders`.`deleted_at` IS NULL
SELECT * FROM `orders` WHERE id IN (?,?) AND `orders`.`deleted_at` IS NULL
SELECT * FROM `orders` WHERE id IN (NULL) AND `orders`.`deleted_at` IS NULL
-- Search.ByIDsIfAny
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL
SELECT * FROM `orders` WHERE id IN (?) AND `orders`.`deleted_at` IS NULL
SELECT * FROM `orders` WHERE id IN (?,?) AND `orders`.`deleted_at` IS NULL
-- Search.ByMap
SELECT * FROM `orders` WHERE (`orders`.`customer_id` = ? AND `orders`.`status` = ?) AND `orders`.`deleted_at` IS NULL
SELECT * FROM `orders` WHERE `orders`.`customer_id` = ? AND `orders`.`deleted_at` IS NULL
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL
SELECT * FROM `orders` WHERE `orders`.`status` = ? AND `orders`.`deleted_at` IS NULL
-- Search.ByName
SELECT * FROM `customers` WHERE `customers`.`deleted_at` IS NULL
SELECT * FROM `customers` WHERE name = ? AND `customers`.`deleted_at` IS NULL
-- Search.ByStruct
SELECT * FROM `orders` WHERE (`orders`.`customer_id` = ? AND `orders`.`remark` = ?) AND `orders`.`deleted_at` IS NULL
SELECT * FROM `orders` WHERE (`orders`.`customer_id` = ? AND `orders`.`status` = ? AND `orders`.`remark` = ?) AND `orders`.`deleted_at` IS NULL
SELECT * FROM `orders` WHERE (`orders`.`customer_id` = ? AND `orders`.`status` = ?) AND `orders`.`deleted_at` IS NULL
SELECT * FROM `orders` WHERE (`orders`.`status` = ? AND `orders`.`remark` = ?) AND `orders`.`deleted_at` IS NULL
SELECT * FROM `orders` WHERE `orders`.`customer_id` = ? AND `orders`.`deleted_at` IS NULL
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL
SELECT * FROM `orders` WHERE `orders`.`remark` = ? AND `orders`.`deleted_at` IS NULL
SELECT * FROM `orders` WHERE `orders`.`status` = ? AND `orders`.`deleted_at` IS NULL
-- Search.BySwitch
SELECT * FROM `orders` WHERE total > ? AND status <> ? AND `orders`.`deleted_at` IS NULL
SELECT * FROM `orders` WHERE total > ? AND status = ? AND `orders`.`deleted_at` IS NULL
-- Search.ByTwo
SELECT * FROM `customers` WHERE `customers`.`deleted_at` IS NULL ORDER BY id DESC
SELECT * FROM `customers` WHERE email = ? AND `customers`.`deleted_at` IS NULL ORDER BY id DESC
SELECT * FROM `customers` WHERE name LIKE ? AND `customers`.`deleted_at` IS NULL ORDER BY id DESC
SELECT * FROM `customers` WHERE name LIKE ? AND email = ? AND `customers`.`deleted_at` IS NULL ORDER BY id DESC
-- Search.DroppedResult
SELECT * FROM `customers` WHERE `customers`.`deleted_at` IS NULL
SELECT * FROM `customers` WHERE active = ? AND `customers`.`deleted_at` IS NULL
SELECT * FROM `customers` WHERE active = ? AND name = ? AND `customers`.`deleted_at` IS NULL
-- Search.GroupedOr
SELECT * FROM `orders` WHERE total > 0 AND (remark = ? OR status = ?) AND `orders`.`deleted_at` IS NULL
SELECT * FROM `orders` WHERE total > 0 AND remark = ? AND `orders`.`deleted_at` IS NULL
-- Search.InLoop
SELECT * FROM `orders` WHERE remark LIKE ? AND remark LIKE ? AND `orders`.`deleted_at` IS NULL
-- Search.JoinIfNeeded
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL
SELECT `orders`.`id`,`orders`.`created_at`,`orders`.`updated_at`,`orders`.`deleted_at`,`orders`.`customer_id`,`orders`.`status`,`orders`.`total`,`orders`.`placed_at`,`orders`.`remark` FROM `orders` JOIN customers ON customers.id = orders.customer_id WHERE customers.email = ? AND `orders`.`deleted_at` IS NULL
-- Search.Joined
SELECT * FROM `customers` WHERE (id > ? AND active = ?) AND `customers`.`deleted_at` IS NULL
SELECT * FROM `customers` WHERE (id > ? AND name = ? AND active = ?) AND `customers`.`deleted_at` IS NULL
SELECT * FROM `customers` WHERE (id > ? AND name = ?) AND `customers`.`deleted_at` IS NULL
SELECT * FROM `customers` WHERE id > ? AND `customers`.`deleted_at` IS NULL
-- Search.LimitIfPositive
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL ORDER BY id
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL ORDER BY id LIMIT ?
-- Search.OrInLoop
SELECT * FROM `orders` WHERE (total > ? OR id = ? OR id = ?) AND `orders`.`deleted_at` IS NULL
SELECT * FROM `orders` WHERE (total > ? OR id = ?) AND `orders`.`deleted_at` IS NULL
SELECT * FROM `orders` WHERE total > ? AND `orders`.`deleted_at` IS NULL
-- Search.Page
SELECT * FROM `order_lines` WHERE `order_lines`.`order_id` = ?
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL 
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL LIMIT ?
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL LIMIT ? OFFSET ?
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL OFFSET ?
SELECT * FROM `orders` WHERE customer_id = ? AND `orders`.`deleted_at` IS NULL 
SELECT * FROM `orders` WHERE customer_id = ? AND `orders`.`deleted_at` IS NULL LIMIT ?
SELECT * FROM `orders` WHERE customer_id = ? AND `orders`.`deleted_at` IS NULL LIMIT ? OFFSET ?
SELECT * FROM `orders` WHERE customer_id = ? AND `orders`.`deleted_at` IS NULL OFFSET ?
SELECT * FROM `orders` WHERE status = ? AND `orders`.`deleted_at` IS NULL 
SELECT * FROM `orders` WHERE status = ? AND `orders`.`deleted_at` IS NULL LIMIT ?
SELECT * FROM `orders` WHERE status = ? AND `orders`.`deleted_at` IS NULL LIMIT ? OFFSET ?
SELECT * FROM `orders` WHERE status = ? AND `orders`.`deleted_at` IS NULL OFFSET ?
SELECT * FROM `orders` WHERE status = ? AND customer_id = ? AND `orders`.`deleted_at` IS NULL 
SELECT * FROM `orders` WHERE status = ? AND customer_id = ? AND `orders`.`deleted_at` IS NULL LIMIT ?
SELECT * FROM `orders` WHERE status = ? AND customer_id = ? AND `orders`.`deleted_at` IS NULL LIMIT ? OFFSET ?
SELECT * FROM `orders` WHERE status = ? AND customer_id = ? AND `orders`.`deleted_at` IS NULL OFFSET ?
SELECT count(*) FROM `orders` WHERE `orders`.`deleted_at` IS NULL
SELECT count(*) FROM `orders` WHERE customer_id = ? AND `orders`.`deleted_at` IS NULL
SELECT count(*) FROM `orders` WHERE status = ? AND `orders`.`deleted_at` IS NULL
SELECT count(*) FROM `orders` WHERE status = ? AND customer_id = ? AND `orders`.`deleted_at` IS NULL
-- Search.PreloadIf
SELECT * FROM `order_lines` WHERE `order_lines`.`order_id` = ?
SELECT * FROM `orders` WHERE id = ? AND `orders`.`deleted_at` IS NULL ORDER BY `orders`.`id` LIMIT ?
-- Search.RawIf
SELECT id, total FROM orders WHERE deleted_at IS NULL
SELECT id, total FROM orders WHERE deleted_at IS NULL AND status = ?
-- Search.Scoped
SELECT * FROM `orders` WHERE status = ? AND total > ? AND `orders`.`deleted_at` IS NULL LIMIT ?
SELECT * FROM `orders` WHERE status = ? AND total > ? AND `orders`.`deleted_at` IS NULL LIMIT ? OFFSET ?
SELECT * FROM `orders` WHERE total > ? AND `orders`.`deleted_at` IS NULL LIMIT ?
SELECT * FROM `orders` WHERE total > ? AND `orders`.`deleted_at` IS NULL LIMIT ? OFFSET ?
-- Search.Sorted
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL ORDER BY created_at
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL ORDER BY created_at DESC
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL ORDER BY total
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL ORDER BY total DESC
-- Search.SortedByFormat
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL ORDER BY total asc, id asc
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL ORDER BY total desc, id desc
-- Search.WithDeleted
SELECT * FROM `orders`
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL
-- Writes.AssociationAppend
INSERT INTO `order_tags` (`order_id`,`tag_code`) VALUES (?,?) ON DUPLICATE KEY UPDATE `order_id`=`order_id`
INSERT INTO `tags` (`code`,`label`) VALUES (?,?) ON DUPLICATE KEY UPDATE `code`=`code`
UPDATE `orders` SET `updated_at`=? WHERE `orders`.`deleted_at` IS NULL AND `id` = ?
-- Writes.AssociationClear
DELETE FROM `order_tags` WHERE `order_tags`.`order_id` = ?
-- Writes.AssociationDelete
UPDATE `order_lines` SET `order_id`=? WHERE `order_lines`.`order_id` = ? AND `order_lines`.`id` = ?
-- Writes.AssociationReplace
DELETE FROM `order_tags` WHERE `order_tags`.`order_id` = ? AND `order_tags`.`tag_code` NOT IN (?,?)
INSERT INTO `order_tags` (`order_id`,`tag_code`) VALUES (?,?),(?,?) ON DUPLICATE KEY UPDATE `order_id`=`order_id`
INSERT INTO `tags` (`code`,`label`) VALUES (?,?),(?,?) ON DUPLICATE KEY UPDATE `code`=`code`
UPDATE `orders` SET `updated_at`=? WHERE `orders`.`deleted_at` IS NULL AND `id` = ?
-- Writes.BeginCommit
DELETE FROM order_lines WHERE order_id = ?
-- Writes.Create
INSERT INTO `customers` (`created_at`,`updated_at`,`deleted_at`,`name`,`email`,`phone`,`active`,`address_city`,`address_zip_code`) VALUES (?,?,?,?,?,?,?,?,?)
-- Writes.CreateInBatches
INSERT INTO `order_lines` (`order_id`,`sku`,`quantity`,`unit_price`) VALUES (?,?,?,?)
INSERT INTO `order_lines` (`order_id`,`sku`,`quantity`,`unit_price`) VALUES (?,?,?,?),(?,?,?,?)
-- Writes.CreateMany
INSERT INTO `order_lines` (`order_id`,`sku`,`quantity`,`unit_price`) VALUES (?,?,?,?),(?,?,?,?)
-- Writes.CreateMap
INSERT INTO `tags` (`code`,`label`) VALUES (?,?)
-- Writes.CreateOrAdd
INSERT INTO `order_lines` (`order_id`,`sku`,`quantity`,`unit_price`,`id`) VALUES (?,?,?,?,?) ON DUPLICATE KEY UPDATE `quantity`=order_lines.quantity + ?
-- Writes.CreateOrIgnore
INSERT INTO `tags` (`code`,`label`) VALUES (?,?) ON DUPLICATE KEY UPDATE `code`=`code`
-- Writes.CreateOrUpdateAll
INSERT INTO `orders` (`created_at`,`updated_at`,`deleted_at`,`customer_id`,`status`,`total`,`placed_at`,`remark`,`id`) VALUES (?,?,?,?,?,?,?,?,?) ON DUPLICATE KEY UPDATE `updated_at`=?,`deleted_at`=VALUES(`deleted_at`),`customer_id`=VALUES(`customer_id`),`status`=VALUES(`status`),`total`=VALUES(`total`),`placed_at`=VALUES(`placed_at`),`remark`=VALUES(`remark`)
-- Writes.CreateOrUpdateColumns
INSERT INTO `tags` (`code`,`label`) VALUES (?,?) ON DUPLICATE KEY UPDATE `label`=VALUES(`label`)
-- Writes.CreateSelected
INSERT INTO `customers` (`created_at`,`updated_at`,`name`,`email`) VALUES (?,?,?,?)
-- Writes.CreateWithChildren
INSERT INTO `customers` (`created_at`,`updated_at`,`deleted_at`,`name`,`email`,`phone`,`active`,`address_city`,`address_zip_code`) VALUES (?,?,?,?,?,?,?,?,?) ON DUPLICATE KEY UPDATE `id`=`id`
INSERT INTO `order_lines` (`order_id`,`sku`,`quantity`,`unit_price`) VALUES (?,?,?,?),(?,?,?,?) ON DUPLICATE KEY UPDATE `order_id`=VALUES(`order_id`)
INSERT INTO `order_tags` (`order_id`,`tag_code`) VALUES (?,?) ON DUPLICATE KEY UPDATE `order_id`=`order_id`
INSERT INTO `orders` (`created_at`,`updated_at`,`deleted_at`,`customer_id`,`status`,`total`,`placed_at`,`remark`) VALUES (?,?,?,?,?,?,?,?)
INSERT INTO `tags` (`code`,`label`) VALUES (?,?) ON DUPLICATE KEY UPDATE `code`=`code`
-- Writes.CreateWithDefault
INSERT INTO `product_reviews` (`order_id`,`body`,`rating`,`created_at`) VALUES (?,?,?,?)
INSERT INTO `product_reviews` (`order_id`,`body`,`rating`,`created_at`,`token`) VALUES (?,?,?,?,?)
-- Writes.CreateWithKey
INSERT INTO `orders` (`created_at`,`updated_at`,`deleted_at`,`customer_id`,`status`,`total`,`placed_at`,`remark`) VALUES (?,?,?,?,?,?,?,?)
INSERT INTO `orders` (`created_at`,`updated_at`,`deleted_at`,`customer_id`,`status`,`total`,`placed_at`,`remark`,`id`) VALUES (?,?,?,?,?,?,?,?,?)
-- Writes.CreateWithoutChildren
INSERT INTO `orders` (`created_at`,`updated_at`,`deleted_at`,`customer_id`,`status`,`total`,`placed_at`,`remark`) VALUES (?,?,?,?,?,?,?,?)
-- Writes.Delete
UPDATE `orders` SET `deleted_at`=? WHERE `orders`.`id` = ? AND `orders`.`deleted_at` IS NULL
-- Writes.DeleteForever
DELETE FROM `orders` WHERE id = ?
-- Writes.DeleteIf
UPDATE `orders` SET `deleted_at`=? WHERE total = ? AND `orders`.`deleted_at` IS NULL
UPDATE `orders` SET `deleted_at`=? WHERE total = ? AND status = ? AND `orders`.`deleted_at` IS NULL
-- Writes.DeleteLoaded
UPDATE `orders` SET `deleted_at`=? WHERE `orders`.`id` = ? AND `orders`.`deleted_at` IS NULL
-- Writes.DeleteMany
DELETE FROM `order_lines` WHERE `order_lines`.`id` = ?
DELETE FROM `order_lines` WHERE `order_lines`.`id` IN (?,?)
-- Writes.DeleteRow
DELETE FROM `order_lines` WHERE order_id = ? AND sku = ?
-- Writes.DeleteWhere
UPDATE `orders` SET `deleted_at`=? WHERE status = ? AND `orders`.`deleted_at` IS NULL
-- Writes.Exec
UPDATE orders SET status = ? WHERE id IN (?)
UPDATE orders SET status = ? WHERE id IN (?,?)
UPDATE orders SET status = ? WHERE id IN (NULL)
-- Writes.FirstOrCreate
INSERT INTO `customers` (`created_at`,`updated_at`,`deleted_at`,`name`,`email`,`phone`,`active`,`address_city`,`address_zip_code`) VALUES (?,?,?,?,?,?,?,?,?)
SELECT * FROM `customers` WHERE `customers`.`email` = ? AND `customers`.`deleted_at` IS NULL ORDER BY `customers`.`id` LIMIT ?
-- Writes.FirstOrCreateAssign
INSERT INTO `tags` (`code`,`label`) VALUES (?,?)
SELECT * FROM `tags` WHERE code = ? ORDER BY `tags`.`code` LIMIT ?
UPDATE `tags` SET `label`=? WHERE code = ? AND `code` = ?
-- Writes.FirstOrInit
SELECT * FROM `tags` WHERE `tags`.`code` = ? ORDER BY `tags`.`code` LIMIT ?
-- Writes.GenericCreate
INSERT INTO `tags` (`code`,`label`) VALUES (?,?)
-- Writes.GenericUpdate
UPDATE `orders` SET `status`=?,`updated_at`=? WHERE id = ? AND `orders`.`deleted_at` IS NULL
-- Writes.Save
INSERT INTO `orders` (`created_at`,`updated_at`,`deleted_at`,`customer_id`,`status`,`total`,`placed_at`,`remark`) VALUES (?,?,?,?,?,?,?,?)
INSERT INTO `orders` (`created_at`,`updated_at`,`deleted_at`,`customer_id`,`status`,`total`,`placed_at`,`remark`,`id`) VALUES (?,?,?,?,?,?,?,?,?) ON DUPLICATE KEY UPDATE `updated_at`=?,`deleted_at`=VALUES(`deleted_at`),`customer_id`=VALUES(`customer_id`),`status`=VALUES(`status`),`total`=VALUES(`total`),`placed_at`=VALUES(`placed_at`),`remark`=VALUES(`remark`)
UPDATE `orders` SET `created_at`=?,`updated_at`=?,`deleted_at`=?,`customer_id`=?,`status`=?,`total`=?,`placed_at`=?,`remark`=? WHERE `orders`.`deleted_at` IS NULL AND `id` = ?
-- Writes.SaveLoaded
INSERT INTO `orders` (`created_at`,`updated_at`,`deleted_at`,`customer_id`,`status`,`total`,`placed_at`,`remark`,`id`) VALUES (?,?,?,?,?,?,?,?,?) ON DUPLICATE KEY UPDATE `updated_at`=?,`deleted_at`=VALUES(`deleted_at`),`customer_id`=VALUES(`customer_id`),`status`=VALUES(`status`),`total`=VALUES(`total`),`placed_at`=VALUES(`placed_at`),`remark`=VALUES(`remark`)
SELECT * FROM `orders` WHERE id = ? AND `orders`.`deleted_at` IS NULL ORDER BY `orders`.`id` LIMIT ?
UPDATE `orders` SET `created_at`=?,`updated_at`=?,`deleted_at`=?,`customer_id`=?,`status`=?,`total`=?,`placed_at`=?,`remark`=? WHERE `orders`.`deleted_at` IS NULL AND `id` = ?
-- Writes.SaveMany
INSERT INTO `tags` (`code`,`label`) VALUES (?,?),(?,?) ON DUPLICATE KEY UPDATE `label`=VALUES(`label`)
-- Writes.Transaction
INSERT INTO `product_reviews` (`order_id`,`body`,`rating`,`created_at`) VALUES (?,?,?,?)
SELECT * FROM `orders` WHERE id = ? AND `orders`.`deleted_at` IS NULL ORDER BY `orders`.`id` LIMIT ? FOR UPDATE
UPDATE `orders` SET `status`=?,`updated_at`=? WHERE `orders`.`deleted_at` IS NULL AND `id` = ?
-- Writes.TransactionInside
DELETE FROM `order_lines` WHERE `order_lines`.`id` = ?
ROLLBACK TO SAVEPOINT sp
SAVEPOINT sp
-- Writes.UpdateAll
UPDATE `orders` SET `total`=?,`updated_at`=? WHERE `orders`.`deleted_at` IS NULL
-- Writes.UpdateByModel
UPDATE `orders` SET `remark`=?,`updated_at`=? WHERE `orders`.`deleted_at` IS NULL AND `id` = ?
-- Writes.UpdateColumn
UPDATE `orders` SET `total`=total + ? WHERE id = ? AND `orders`.`deleted_at` IS NULL
-- Writes.UpdateColumnOfOne
UPDATE `orders` SET `status`=?,`updated_at`=? WHERE id = ? AND `orders`.`deleted_at` IS NULL
-- Writes.UpdateExpr
UPDATE `order_lines` SET `quantity`=quantity - ? WHERE id = ?
-- Writes.UpdateReturning
UPDATE `orders` SET `status`=?,`updated_at`=? WHERE status = ? AND `orders`.`deleted_at` IS NULL
-- Writes.UpdateSubquery
UPDATE `orders` SET `total`=(SELECT SUM(quantity * unit_price) FROM `order_lines` WHERE order_id = orders.id),`updated_at`=? WHERE id = ? AND `orders`.`deleted_at` IS NULL
-- Writes.UpdateTable
UPDATE `orders` SET `total`=? WHERE id = ?
-- Writes.UpdatesMap
UPDATE `orders` SET `remark`=?,`status`=?,`total`=?,`updated_at`=? WHERE id = ? AND `orders`.`deleted_at` IS NULL
-- Writes.UpdatesMapIf
UPDATE `customers` SET `active`=?,`name`=?,`phone`=?,`updated_at`=? WHERE id = ? AND `customers`.`deleted_at` IS NULL
UPDATE `customers` SET `active`=?,`phone`=?,`updated_at`=? WHERE id = ? AND `customers`.`deleted_at` IS NULL
UPDATE `customers` SET `name`=?,`phone`=?,`updated_at`=? WHERE id = ? AND `customers`.`deleted_at` IS NULL
UPDATE `customers` SET `phone`=?,`updated_at`=? WHERE id = ? AND `customers`.`deleted_at` IS NULL
-- Writes.UpdatesOwn
UPDATE `customers` SET `updated_at`=?,`active`=? WHERE `customers`.`deleted_at` IS NULL AND `id` = ?
UPDATE `customers` SET `updated_at`=?,`name`=?,`active`=? WHERE `customers`.`deleted_at` IS NULL AND `id` = ?
-- Writes.UpdatesSelected
UPDATE `orders` SET `updated_at`=?,`total`=?,`remark`=? WHERE id = ? AND `orders`.`deleted_at` IS NULL
-- Writes.UpdatesStruct
UPDATE `orders` SET `updated_at`=?,`status`=? WHERE id = ? AND `orders`.`deleted_at` IS NULL
UPDATE `orders` SET `updated_at`=?,`status`=?,`remark`=? WHERE id = ? AND `orders`.`deleted_at` IS NULL
UPDATE `orders` SET `updated_at`=?,`status`=?,`total`=? WHERE id = ? AND `orders`.`deleted_at` IS NULL
UPDATE `orders` SET `updated_at`=?,`status`=?,`total`=?,`remark`=? WHERE id = ? AND `orders`.`deleted_at` IS NULL
-- More.ClauseConditions
SELECT * FROM `orders` WHERE (`status` = ? OR `total` >= ?) AND `remark` <> ? AND `remark` LIKE ? AND `orders`.`deleted_at` IS NULL
-- More.CollectedKeys
SELECT * FROM `order_lines` WHERE order_id IN (?)
SELECT * FROM `order_lines` WHERE order_id IN (NULL)
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL
-- More.CollectedRows
INSERT INTO `order_lines` (`order_id`,`sku`,`quantity`,`unit_price`) VALUES (?,?,?,?)
INSERT INTO `order_lines` (`order_id`,`sku`,`quantity`,`unit_price`) VALUES (?,?,?,?),(?,?,?,?)
INSERT INTO `order_lines` (`order_id`,`sku`,`quantity`,`unit_price`) VALUES (?,?,?,?),(?,?,?,?),(?,?,?,?)
-- More.CountAfterFind
SELECT * FROM `orders` WHERE total > ? AND `orders`.`deleted_at` IS NULL LIMIT ? OFFSET ?
SELECT count(*) FROM `orders` WHERE total > ? AND `orders`.`deleted_at` IS NULL 
-- More.CreateOnce
INSERT INTO `coupons` (`code`,`deleted_at`) VALUES (?,?)
SELECT * FROM `customers` WHERE email = ? AND `customers`.`deleted_at` IS NULL ORDER BY `customers`.`id` LIMIT ?
-- More.GivenAway
SELECT * FROM `coupons` WHERE `coupons`.`id` = ? AND `coupons`.`deleted_at` = ? ORDER BY `coupons`.`id` LIMIT ?
-- More.GroupOfGroups
SELECT * FROM `orders` WHERE ((status = ? AND (total > ? OR total < ?)) OR (remark = ? AND customer_id = ?)) AND `orders`.`deleted_at` IS NULL
-- More.HavingTwice
SELECT `status`,count(*) AS count FROM `orders` WHERE `orders`.`deleted_at` IS NULL GROUP BY `status`,`customer_id` HAVING count(*) > ? AND (sum(total) > ? OR sum(total) < ?)
-- More.Hook
INSERT INTO `vouchers` (`id`,`code`,`is_deleted`,`deleted_at`) VALUES (?,?,?,?)
-- More.JoinSubquery
SELECT `orders`.`id`,`orders`.`total` FROM `orders` JOIN (SELECT `order_id` FROM `order_lines` WHERE quantity > ? GROUP BY `order_id`) AS big ON big.order_id = orders.id WHERE orders.total > ?
-- More.LimitedDelete
DELETE FROM `order_lines` WHERE quantity = ? ORDER BY id LIMIT ?
-- More.Locked
SELECT * FROM `coupons` WHERE `coupons`.`id` = ? AND `coupons`.`deleted_at` = ? ORDER BY `coupons`.`id` LIMIT ? FOR UPDATE
-- More.ModelDelete
UPDATE `orders` SET `deleted_at`=? WHERE status = ? AND `orders`.`deleted_at` IS NULL
UPDATE `orders` SET `deleted_at`=? WHERE status = ? AND `orders`.`id` = ? AND `orders`.`deleted_at` IS NULL
-- More.NestedJoin
SELECT `order_lines`.`id`,`order_lines`.`order_id`,`order_lines`.`sku`,`order_lines`.`quantity`,`order_lines`.`unit_price`,`Order`.`id` AS `Order__id`,`Order`.`created_at` AS `Order__created_at`,`Order`.`updated_at` AS `Order__updated_at`,`Order`.`deleted_at` AS `Order__deleted_at`,`Order`.`customer_id` AS `Order__customer_id`,`Order`.`status` AS `Order__status`,`Order`.`total` AS `Order__total`,`Order`.`placed_at` AS `Order__placed_at`,`Order`.`remark` AS `Order__remark`,`Order__Customer`.`id` AS `Order__Customer__id`,`Order__Customer`.`created_at` AS `Order__Customer__created_at`,`Order__Customer`.`updated_at` AS `Order__Customer__updated_at`,`Order__Customer`.`deleted_at` AS `Order__Customer__deleted_at`,`Order__Customer`.`name` AS `Order__Customer__name`,`Order__Customer`.`email` AS `Order__Customer__email`,`Order__Customer`.`phone` AS `Order__Customer__phone`,`Order__Customer`.`active` AS `Order__Customer__active`,`Order__Customer`.`address_city` AS `Order__Customer__address_city`,`Order__Customer`.`address_zip_code` AS `Order__Customer__address_zip_code` FROM `order_lines` LEFT JOIN `orders` `Order` ON `order_lines`.`order_id` = `Order`.`id` AND `Order`.`deleted_at` IS NULL LEFT JOIN `customers` `Order__Customer` ON `Order`.`customer_id` = `Order__Customer`.`id` AND `Order__Customer`.`deleted_at` IS NULL WHERE Order__Customer.name = ?
-- More.NotLocked
SELECT * FROM `coupons` WHERE `coupons`.`id` = ? AND `coupons`.`deleted_at` = ? ORDER BY `coupons`.`id` LIMIT ?
-- More.NotStruct
SELECT * FROM `orders` WHERE (`orders`.`customer_id` <> ? AND `orders`.`status` <> ?) AND `orders`.`id` NOT IN (?,?) AND `orders`.`deleted_at` IS NULL
-- More.NotText
SELECT * FROM `orders` WHERE NOT (status = ? OR total = ?) AND `remark` <> ? AND `orders`.`deleted_at` IS NULL
-- More.OrFirst
SELECT * FROM `orders` WHERE (status = ? AND total > ?) AND `orders`.`deleted_at` IS NULL
-- More.OrMap
SELECT * FROM `orders` WHERE (total > ? OR (`orders`.`remark` = ? AND `orders`.`status` = ?)) AND `orders`.`deleted_at` IS NULL
-- More.OrderByMany
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL ORDER BY `total` DESC,`orders`.`id`
-- More.PluginDelete
UPDATE `coupons` SET `deleted_at`=? WHERE id = ? AND `coupons`.`deleted_at` = ?
-- More.PluginFind
SELECT * FROM `coupons` WHERE (code = ? OR code = ?) AND `coupons`.`deleted_at` = ?
-- More.PluginFlag
UPDATE `vouchers` SET `is_deleted`=?,`deleted_at`=? WHERE code = ? AND `vouchers`.`is_deleted` = ?
-- More.PluginUpdate
UPDATE `coupons` SET `code`=? WHERE id = ? AND `coupons`.`deleted_at` = ?
-- More.PreloadNestedCondition
SELECT * FROM `customers` WHERE `customers`.`deleted_at` IS NULL
SELECT * FROM `order_lines` WHERE `order_lines`.`order_id` = ? ORDER BY sku
SELECT * FROM `orders` WHERE `orders`.`customer_id` = ? AND `orders`.`deleted_at` IS NULL
-- More.PreloadOfJoin
SELECT * FROM `order_lines` WHERE `order_lines`.`order_id` = ? AND quantity > ?
SELECT * FROM `profiles` WHERE `profiles`.`customer_id` = ?
SELECT `orders`.`id`,`orders`.`created_at`,`orders`.`updated_at`,`orders`.`deleted_at`,`orders`.`customer_id`,`orders`.`status`,`orders`.`total`,`orders`.`placed_at`,`orders`.`remark`,`Customer`.`id` AS `Customer__id`,`Customer`.`created_at` AS `Customer__created_at`,`Customer`.`updated_at` AS `Customer__updated_at`,`Customer`.`deleted_at` AS `Customer__deleted_at`,`Customer`.`name` AS `Customer__name`,`Customer`.`email` AS `Customer__email`,`Customer`.`phone` AS `Customer__phone`,`Customer`.`active` AS `Customer__active`,`Customer`.`address_city` AS `Customer__address_city`,`Customer`.`address_zip_code` AS `Customer__address_zip_code` FROM `orders` LEFT JOIN `customers` `Customer` ON `orders`.`customer_id` = `Customer`.`id` AND `Customer`.`deleted_at` IS NULL WHERE `orders`.`deleted_at` IS NULL
-- More.PreloadUnscoped
SELECT * FROM `customers`
SELECT * FROM `orders` WHERE `orders`.`customer_id` = ?
-- More.SaveHook
INSERT INTO `vouchers` (`id`,`code`,`is_deleted`,`deleted_at`) VALUES (?,?,?,?)
-- More.SaveOne
INSERT INTO `customers` (`created_at`,`updated_at`,`deleted_at`,`name`,`email`,`phone`,`active`,`address_city`,`address_zip_code`) VALUES (?,?,?,?,?,?,?,?,?)
INSERT INTO `profiles` (`motto`,`customer_id`) VALUES (?,?) ON DUPLICATE KEY UPDATE `customer_id`=VALUES(`customer_id`)
-- More.SaveSelected
UPDATE `orders` SET `updated_at`=?,`status`=?,`total`=? WHERE `orders`.`deleted_at` IS NULL AND `id` = ?
-- More.SchemaTable
SELECT * FROM `archive`.`orders` WHERE total > ?
-- More.SecondTry
SELECT * FROM `customers` WHERE email = ? AND `customers`.`deleted_at` IS NULL ORDER BY `customers`.`id` LIMIT ?
SELECT * FROM `customers` WHERE name = ? AND `customers`.`deleted_at` IS NULL ORDER BY `customers`.`id` LIMIT ?
-- More.SelectSubquery
SELECT id, (SELECT SUM(quantity) FROM `order_lines` WHERE order_id = orders.id) AS total FROM `orders` WHERE status = ? AND `orders`.`deleted_at` IS NULL
-- More.Shadowed
SELECT * FROM `orders` WHERE `orders`.`deleted_at` IS NULL
SELECT * FROM `orders` WHERE status = ? AND total > ? AND `orders`.`deleted_at` IS NULL
-- More.TypedList
SELECT * FROM `orders` WHERE status IN (?,?) AND `status` = (?,?) AND `orders`.`deleted_at` IS NULL
-- More.UpdateColumnsStruct
UPDATE `orders` SET `total`=? WHERE id = ? AND `orders`.`deleted_at` IS NULL
-- More.UpdateLoaded
SELECT * FROM `orders` WHERE `orders`.`id` = ? AND `orders`.`deleted_at` IS NULL ORDER BY `orders`.`id` LIMIT ?
UPDATE `orders` SET `updated_at`=?,`status`=? WHERE `orders`.`deleted_at` IS NULL AND `id` = ?
UPDATE `orders` SET `updated_at`=?,`status`=?,`remark`=? WHERE `orders`.`deleted_at` IS NULL AND `id` = ?
-- More.UpdateOmit
UPDATE `orders` SET `status`=? WHERE id = ? AND `orders`.`deleted_at` IS NULL
-- More.UpdatePointer
UPDATE `orders` SET `updated_at`=? WHERE `orders`.`deleted_at` IS NULL AND `id` = ?
UPDATE `orders` SET `updated_at`=?,`total`=? WHERE `orders`.`deleted_at` IS NULL AND `id` = ?
-- More.UpdateSelectMap
UPDATE `orders` SET `status`=?,`updated_at`=? WHERE id = ? AND `orders`.`deleted_at` IS NULL
-- Checks.AfterFind
SELECT * FROM `watcheds` WHERE `watcheds`.`id` = ? ORDER BY `watcheds`.`id` LIMIT ?
UPDATE seen SET n = n + 1
-- Checks.Allowed
SELECT * FROM `goods` ORDER BY age
SELECT * FROM `goods` ORDER BY id
SELECT * FROM `goods` ORDER BY kind DESC
-- Checks.Batches
INSERT INTO `entries` (`text`) VALUES (?)
SELECT * FROM `memos` WHERE id > ? AND `memos`.`deleted_at` IS NULL ORDER BY `memos`.`id` LIMIT ?
-- Checks.BeginDefer
DELETE FROM `goods` WHERE `goods`.`id` = ?
INSERT INTO `entries` (`text`) VALUES (?)
-- Checks.BigHelper
SELECT * FROM `memos` WHERE text = ? AND `memos`.`deleted_at` IS NULL ORDER BY id desc LIMIT ?
UPDATE each SET n = ?
UPDATE none SET n = 1
-- Checks.BigHelperMake
SELECT * FROM `memos` WHERE text = ? AND `memos`.`deleted_at` IS NULL ORDER BY id desc LIMIT ?
UPDATE each SET n = ?
-- Checks.BigHelperOne
SELECT * FROM `memos` WHERE text = ? AND `memos`.`deleted_at` IS NULL ORDER BY id desc LIMIT ?
UPDATE `memos` SET `text`=?,`updated_at`=? WHERE `memos`.`deleted_at` IS NULL AND `id` = ?
UPDATE none SET n = 1
-- Checks.BigHelperVar
SELECT * FROM `memos` WHERE text = ? AND `memos`.`deleted_at` IS NULL ORDER BY id desc LIMIT ?
UPDATE each SET n = ?
UPDATE none SET n = 1
-- Checks.BreakInKnown
UPDATE known SET a = 1
-- Checks.Builder
SELECT * FROM goods WHERE 1=1
SELECT * FROM goods WHERE 1=1 AND age = ?
SELECT * FROM goods WHERE 1=1 AND kind = ?
SELECT * FROM goods WHERE 1=1 AND kind = ? AND age = ?
-- Checks.Channel
UPDATE ch SET n = ?
-- Checks.Collected
UPDATE none SET n = 1
UPDATE some SET n = 1
-- Checks.Collected2
UPDATE none SET n = 1
UPDATE some SET n = 1
-- Checks.Conds
SELECT * FROM `goods`
SELECT * FROM `goods` WHERE age = ?
SELECT * FROM `goods` WHERE kind = ?
SELECT * FROM `goods` WHERE kind = ? AND age = ?
-- Checks.ConflictList
INSERT INTO `memos` (`text`,`created_at`,`updated_at`,`deleted_at`) VALUES (?,?,?,?)
INSERT INTO `memos` (`text`,`created_at`,`updated_at`,`deleted_at`) VALUES (?,?,?,?) ON DUPLICATE KEY UPDATE `text`=?
INSERT INTO `memos` (`text`,`created_at`,`updated_at`,`deleted_at`) VALUES (?,?,?,?) ON DUPLICATE KEY UPDATE `updated_at`=?,`text`=VALUES(`text`),`deleted_at`=VALUES(`deleted_at`)
-- Checks.CopyArgument
INSERT INTO `memos` (`text`,`created_at`,`updated_at`,`deleted_at`) VALUES (?,?,?,?)
-- Checks.CopyElements
INSERT INTO `goods` (`vendor_id`,`kind`,`age`) VALUES (?,?,?),(?,?,?)
-- Checks.CopyParam
INSERT INTO `crates` (`code`,`amount`) VALUES (?,?)
UPDATE `crates` SET `code`=? WHERE `id` = ?
-- Checks.CopyPointer
INSERT INTO `crates` (`code`,`amount`) VALUES (?,?)
INSERT INTO `crates` (`code`,`amount`,`id`) VALUES (?,?,?) ON DUPLICATE KEY UPDATE `code`=VALUES(`code`),`amount`=VALUES(`amount`)
UPDATE `crates` SET `code`=?,`amount`=? WHERE `id` = ?
-- Checks.CountFind
SELECT * FROM `goods` ORDER BY age desc LIMIT ? OFFSET ?
SELECT * FROM `goods` WHERE kind = ? ORDER BY age desc LIMIT ? OFFSET ?
SELECT count(*) FROM `goods`
SELECT count(*) FROM `goods` WHERE kind = ?
-- Checks.CountOrder
SELECT * FROM `memos` WHERE `memos`.`deleted_at` IS NULL ORDER BY text
SELECT count(*) FROM `memos` WHERE `memos`.`deleted_at` IS NULL
SELECT count(*) FROM `memos` WHERE `memos`.`deleted_at` IS NULL LIMIT ?
-- Checks.Counts
SELECT COUNT(DISTINCT(`name`)) FROM `vendors` WHERE `vendors`.`deleted_at` IS NULL
SELECT COUNT(`name`) FROM `vendors` WHERE `vendors`.`deleted_at` IS NULL
SELECT count(*) FROM `vendors` WHERE `vendors`.`deleted_at` IS NULL
SELECT count(*) FROM `vendors` WHERE `vendors`.`deleted_at` IS NULL GROUP BY `name`
SELECT count(*) FROM `vendors` WHERE level = 1
-- Checks.CreateAssoc
INSERT INTO `labels` (`word`) VALUES (?) ON DUPLICATE KEY UPDATE `id`=`id`
INSERT INTO `labels` (`word`,`id`) VALUES (?,?) ON DUPLICATE KEY UPDATE `id`=`id`
INSERT INTO `vendor_tags` (`vendor_id`,`label_id`) VALUES (?,?) ON DUPLICATE KEY UPDATE `vendor_id`=`vendor_id`
INSERT INTO `vendors` (`created_at`,`updated_at`,`deleted_at`,`name`,`level`,`active`,`market_id`) VALUES (?,?,?,?,?,?,?)
UPDATE `vendors` SET `level`=?,`updated_at`=? WHERE level = 1 AND `vendors`.`deleted_at` IS NULL
UPDATE `vendors` SET `level`=?,`updated_at`=? WHERE level = 1 AND `vendors`.`deleted_at` IS NULL AND `id` = ?
UPDATE `vendors` SET `updated_at`=? WHERE `vendors`.`deleted_at` IS NULL AND `id` = ?
-- Checks.CreateByHelper
INSERT INTO `vendors` (`created_at`,`updated_at`,`deleted_at`,`name`,`level`,`active`,`market_id`) VALUES (?,?,?,?,?,?,?)
UPDATE `vendors` SET `level`=?,`updated_at`=? WHERE `vendors`.`deleted_at` IS NULL AND `id` = ?
-- Checks.CreateDeleteModel
DELETE FROM `vendors` WHERE `vendors`.`id` = ?
INSERT INTO `vendors` (`created_at`,`updated_at`,`deleted_at`,`name`,`level`,`active`,`market_id`) VALUES (?,?,?,?,?,?,?)
UPDATE `vendors` SET `deleted_at`=? WHERE `vendors`.`id` = ? AND `vendors`.`deleted_at` IS NULL
-- Checks.CreateIfZero
INSERT INTO `vendors` (`created_at`,`updated_at`,`deleted_at`,`name`,`level`,`active`,`market_id`) VALUES (?,?,?,?,?,?,?)
UPDATE made SET n = 1
UPDATE notmade SET n = 1
-- Checks.CreateList
INSERT INTO `memos` (`text`,`created_at`,`updated_at`,`deleted_at`) VALUES (?,?,?,?)
-- Checks.CreateNested
INSERT INTO `goods` (`vendor_id`,`kind`,`age`) VALUES (?,?,?),(?,?,?) ON DUPLICATE KEY UPDATE `vendor_id`=VALUES(`vendor_id`)
INSERT INTO `labels` (`word`) VALUES (?) ON DUPLICATE KEY UPDATE `id`=`id`
INSERT INTO `licenses` (`vendor_id`,`serial`) VALUES (?,?) ON DUPLICATE KEY UPDATE `vendor_id`=VALUES(`vendor_id`)
INSERT INTO `markets` (`title`,`region_id`) VALUES (?,?) ON DUPLICATE KEY UPDATE `id`=`id`
INSERT INTO `regions` (`label`) VALUES (?) ON DUPLICATE KEY UPDATE `id`=`id`
INSERT INTO `vendor_tags` (`vendor_id`,`label_id`) VALUES (?,?) ON DUPLICATE KEY UPDATE `vendor_id`=`vendor_id`
INSERT INTO `vendors` (`created_at`,`updated_at`,`deleted_at`,`name`,`level`,`active`,`market_id`) VALUES (?,?,?,?,?,?,?)
-- Checks.CreateOmit
INSERT INTO `licenses` (`vendor_id`,`serial`) VALUES (?,?) ON DUPLICATE KEY UPDATE `vendor_id`=VALUES(`vendor_id`)
INSERT INTO `vendors` (`created_at`,`updated_at`,`deleted_at`,`name`,`level`,`active`,`market_id`) VALUES (?,?,?,?,?,?,?)
-- Checks.CreateSaveModel
INSERT INTO `vendors` (`created_at`,`updated_at`,`deleted_at`,`name`,`level`,`active`,`market_id`) VALUES (?,?,?,?,?,?,?)
INSERT INTO `vendors` (`created_at`,`updated_at`,`deleted_at`,`name`,`level`,`active`,`market_id`,`id`) VALUES (?,?,?,?,?,?,?,?) ON DUPLICATE KEY UPDATE `updated_at`=?,`deleted_at`=VALUES(`deleted_at`),`name`=VALUES(`name`),`level`=VALUES(`level`),`active`=VALUES(`active`),`market_id`=VALUES(`market_id`)
UPDATE `vendors` SET `created_at`=?,`updated_at`=?,`deleted_at`=?,`name`=?,`level`=?,`active`=?,`market_id`=? WHERE `vendors`.`deleted_at` IS NULL AND `id` = ?
-- Checks.CreateTake
INSERT INTO `vendors` (`created_at`,`updated_at`,`deleted_at`,`name`,`level`,`active`,`market_id`) VALUES (?,?,?,?,?,?,?)
SELECT * FROM `goods` WHERE `goods`.`vendor_id` = ?
SELECT * FROM `vendors` WHERE `vendors`.`deleted_at` IS NULL AND `vendors`.`id` = ? ORDER BY `vendors`.`id` LIMIT ?
SELECT * FROM `vendors` WHERE `vendors`.`deleted_at` IS NULL ORDER BY `vendors`.`id` LIMIT ?
SELECT * FROM `vendors` WHERE `vendors`.`id` = ? AND `vendors`.`deleted_at` IS NULL ORDER BY `vendors`.`id` LIMIT ?
-- Checks.CreateThen
DELETE FROM `crates` WHERE `crates`.`id` = ?
INSERT INTO `crates` (`code`,`amount`) VALUES (?,?)
UPDATE `crates` SET `amount`=? WHERE `id` = ?
-- Checks.CreateThenModelKey
INSERT INTO `vendors` (`created_at`,`updated_at`,`deleted_at`,`name`,`level`,`active`,`market_id`) VALUES (?,?,?,?,?,?,?)
UPDATE `vendors` SET `level`=?,`updated_at`=? WHERE `vendors`.`deleted_at` IS NULL AND `id` = ?
-- Checks.CreateThenPlainKey
INSERT INTO `memos` (`text`,`created_at`,`updated_at`,`deleted_at`) VALUES (?,?,?,?)
UPDATE `memos` SET `text`=?,`updated_at`=? WHERE `memos`.`deleted_at` IS NULL AND `id` = ?
-- Checks.CreateThenSave
INSERT INTO `crates` (`code`,`amount`) VALUES (?,?)
INSERT INTO `crates` (`code`,`amount`,`id`) VALUES (?,?,?) ON DUPLICATE KEY UPDATE `code`=VALUES(`code`),`amount`=VALUES(`amount`)
UPDATE `crates` SET `code`=?,`amount`=? WHERE `id` = ?
-- Checks.CreatedTogether
INSERT INTO `markets` (`title`,`region_id`) VALUES (?,?)
INSERT INTO `markets` (`title`,`region_id`,`id`) VALUES (?,?,?) ON DUPLICATE KEY UPDATE `id`=`id`
INSERT INTO `vendors` (`created_at`,`updated_at`,`deleted_at`,`name`,`level`,`active`,`market_id`) VALUES (?,?,?,?,?,?,?)
SELECT * FROM `markets` WHERE `markets`.`title` = ? ORDER BY `markets`.`id` LIMIT ?
SELECT * FROM `vendors` WHERE `vendors`.`market_id` = ? AND `vendors`.`deleted_at` IS NULL ORDER BY `vendors`.`id` LIMIT ?
-- Checks.DeleteFunc
DELETE FROM `goods` WHERE `goods`.`id` = ?
SELECT * FROM `goods`
-- Checks.Deletes
DELETE FROM `goods` WHERE `goods`.`id` = ?
DELETE FROM `goods` WHERE `goods`.`id` IN (?,?)
DELETE FROM `memos` WHERE text = ?
UPDATE `memos` SET `deleted_at`=? WHERE `memos`.`id` = ? AND `memos`.`deleted_at` IS NULL
UPDATE `memos` SET `deleted_at`=? WHERE id IN (?) AND `memos`.`deleted_at` IS NULL
UPDATE `memos` SET `deleted_at`=? WHERE id IN (?,?) AND `memos`.`deleted_at` IS NULL
UPDATE `memos` SET `deleted_at`=? WHERE id IN (NULL) AND `memos`.`deleted_at` IS NULL
-- Checks.Double
UPDATE `clerks` SET `name`=? WHERE `id` = ?
-- Checks.DoubleCreate
INSERT INTO `clerks` (`name`) VALUES (?)
INSERT INTO `clerks` (`name`,`id`) VALUES (?,?)
-- Checks.DoubleDelete
DELETE FROM `clerks` WHERE `clerks`.`id` = ?
-- Checks.DoubleFirst
SELECT * FROM `clerks` ORDER BY `clerks`.`id` LIMIT ?
SELECT * FROM `clerks` WHERE `clerks`.`id` = ? ORDER BY `clerks`.`id` LIMIT ?
-- Checks.DoublePointer
SELECT * FROM `memos` WHERE `memos`.`id` = ? AND `memos`.`deleted_at` IS NULL ORDER BY `memos`.`id` LIMIT ?
UPDATE `memos` SET `text`=?,`updated_at`=? WHERE `memos`.`deleted_at` IS NULL AND `id` = ?
-- Checks.DoubleSave
INSERT INTO `clerks` (`name`) VALUES (?)
INSERT INTO `clerks` (`name`,`id`) VALUES (?,?) ON DUPLICATE KEY UPDATE `name`=VALUES(`name`)
UPDATE `clerks` SET `name`=? WHERE `id` = ?
-- Checks.DoubleTruck
DELETE FROM `trucks` WHERE `trucks`.`id` = ?
UPDATE `trucks` SET `name`=? WHERE `id` = ?
-- Checks.Element
INSERT INTO `goods` (`vendor_id`,`kind`,`age`,`id`) VALUES (?,?,?,?) ON DUPLICATE KEY UPDATE `vendor_id`=VALUES(`vendor_id`)
SELECT * FROM `goods` WHERE `goods`.`vendor_id` = ?
SELECT * FROM `vendors` WHERE `vendors`.`deleted_at` IS NULL
UPDATE `vendors` SET `level`=?,`updated_at`=? WHERE `vendors`.`deleted_at` IS NULL AND `id` = ?
-- Checks.ErrorLater
INSERT INTO `goods` (`vendor_id`,`kind`,`age`) VALUES (?,?,?)
INSERT INTO `goods` (`vendor_id`,`kind`,`age`,`id`) VALUES (?,?,?,?)
UPDATE `goods` SET `age`=? WHERE id = ?
-- Checks.FilledByHelper
SELECT * FROM `memos` WHERE text = ? AND `memos`.`deleted_at` IS NULL
UPDATE `entries` SET `text`=? WHERE id = ?
-- Checks.FindInList
INSERT INTO `memos` (`text`,`created_at`,`updated_at`,`deleted_at`) VALUES (?,?,?,?)
SELECT * FROM `memos` WHERE `memos`.`deleted_at` IS NULL
-- Checks.FindNotFound
INSERT INTO `memos` (`text`,`created_at`,`updated_at`,`deleted_at`) VALUES (?,?,?,?)
SELECT * FROM `memos` WHERE text = ? AND `memos`.`deleted_at` IS NULL
-- Checks.FirstIsNotFound
INSERT INTO `visits` (`page`,`updated_at`) VALUES (?,?)
SELECT * FROM `visits` WHERE page = ? ORDER BY `visits`.`id` LIMIT ?
UPDATE `visits` SET `page`=?,`updated_at`=? WHERE `id` = ?
-- Checks.FirstOrCreate
INSERT INTO `memos` (`text`,`created_at`,`updated_at`,`deleted_at`,`id`) VALUES (?,?,?,?,?)
SELECT * FROM `memos` WHERE `memos`.`deleted_at` IS NULL ORDER BY `memos`.`id` LIMIT ?
SELECT * FROM `memos` WHERE `memos`.`text` = ? AND `memos`.`deleted_at` IS NULL ORDER BY `memos`.`id` LIMIT ?
-- Checks.FirstOrCreateAssign
INSERT INTO `goods` (`vendor_id`,`kind`,`age`) VALUES (?,?,?)
SELECT * FROM `goods` WHERE vendor_id = ? ORDER BY `goods`.`id` LIMIT ?
UPDATE `goods` SET `kind`=? WHERE vendor_id = ? AND `id` = ?
-- Checks.FirstOrCreateThen
INSERT INTO `vendors` (`created_at`,`updated_at`,`deleted_at`,`name`,`level`,`active`,`market_id`) VALUES (?,?,?,?,?,?,?)
SELECT * FROM `vendors` WHERE name = ? AND `vendors`.`deleted_at` IS NULL ORDER BY `vendors`.`id` LIMIT ?
UPDATE `vendors` SET `level`=?,`updated_at`=? WHERE `vendors`.`deleted_at` IS NULL AND `id` = ?
-- Checks.FirstRound
UPDATE first SET n = 1
UPDATE others SET n = 1
-- Checks.FullBatch
INSERT INTO `full` (`vendor_id`,`kind`,`age`) VALUES (?,?,?),(?,?,?)
INSERT INTO `rest` (`vendor_id`,`kind`,`age`) VALUES (?,?,?)
-- Checks.Generic
SELECT * FROM `memos` WHERE `memos`.`id` = ? AND `memos`.`deleted_at` IS NULL ORDER BY `memos`.`id` LIMIT ?
UPDATE `memos` SET `deleted_at`=? WHERE `memos`.`id` = ? AND `memos`.`deleted_at` IS NULL
-- Checks.Generics
INSERT INTO `memos` (`text`,`created_at`,`updated_at`,`deleted_at`) VALUES (?,?,?,?)
SELECT * FROM `memos` WHERE text = ? AND `memos`.`deleted_at` IS NULL ORDER BY `memos`.`id` LIMIT ?
UPDATE `memos` SET `deleted_at`=? WHERE id = ? AND `memos`.`deleted_at` IS NULL
UPDATE `memos` SET `text`=?,`updated_at`=? WHERE id = ? AND `memos`.`deleted_at` IS NULL
-- Checks.Global
UPDATE `memos` SET `deleted_at`=? WHERE 1 = 1 AND `memos`.`deleted_at` IS NULL
-- Checks.Hooks
DELETE FROM `entries` WHERE text = ?
DELETE FROM `watcheds` WHERE `watcheds`.`id` = ?
INSERT INTO `entries` (`text`) VALUES (?)
INSERT INTO `watcheds` (`text`,`hits`) VALUES (?,?)
UPDATE `watcheds` SET `hits`=?,`text`=? WHERE id = ?
-- Checks.Ignored
INSERT INTO `memos` (`text`,`created_at`,`updated_at`,`deleted_at`) VALUES (?,?,?,?)
INSERT INTO `memos` (`text`,`created_at`,`updated_at`,`deleted_at`,`id`) VALUES (?,?,?,?,?) ON DUPLICATE KEY UPDATE `updated_at`=?,`text`=VALUES(`text`),`deleted_at`=VALUES(`deleted_at`)
SELECT * FROM `memos` WHERE `memos`.`deleted_at` IS NULL ORDER BY `memos`.`id` LIMIT ?
UPDATE `memos` SET `text`=?,`created_at`=?,`updated_at`=?,`deleted_at`=? WHERE `memos`.`deleted_at` IS NULL AND `id` = ?
-- Checks.Init
INSERT INTO `memos` (`text`,`created_at`,`updated_at`,`deleted_at`) VALUES (?,?,?,?)
INSERT INTO `memos` (`text`,`created_at`,`updated_at`,`deleted_at`,`id`) VALUES (?,?,?,?,?) ON DUPLICATE KEY UPDATE `updated_at`=?,`text`=VALUES(`text`),`deleted_at`=VALUES(`deleted_at`)
SELECT * FROM `memos` WHERE `memos`.`deleted_at` IS NULL ORDER BY `memos`.`id` LIMIT ?
SELECT * FROM `memos` WHERE `memos`.`text` = ? AND `memos`.`deleted_at` IS NULL ORDER BY `memos`.`id` LIMIT ?
UPDATE `memos` SET `text`=?,`created_at`=?,`updated_at`=?,`deleted_at`=? WHERE `memos`.`deleted_at` IS NULL AND `id` = ?
-- Checks.Inline
SELECT * FROM `memos` WHERE (text = ? OR text = ?) AND `memos`.`deleted_at` IS NULL ORDER BY `memos`.`id` DESC LIMIT ?
SELECT * FROM `memos` WHERE `memos`.`id` = ? AND `memos`.`deleted_at` IS NULL ORDER BY `memos`.`id` LIMIT ?
SELECT * FROM `memos` WHERE `memos`.`text` = ? AND `memos`.`deleted_at` IS NULL LIMIT ?
SELECT * FROM `memos` WHERE id = ? AND `memos`.`deleted_at` IS NULL ORDER BY `memos`.`id` LIMIT ?
-- Checks.Interface
UPDATE moved SET n = 1
UPDATE moved SET n = 2
-- Checks.Joins
SELECT * FROM `labels` WHERE `labels`.`id` = ?
SELECT * FROM `vendor_tags` WHERE `vendor_tags`.`vendor_id` = ?
SELECT `vendors`.`id`,`vendors`.`created_at`,`vendors`.`updated_at`,`vendors`.`deleted_at`,`vendors`.`name`,`vendors`.`level`,`vendors`.`active`,`vendors`.`market_id`,`Market`.`id` AS `Market__id`,`Market`.`title` AS `Market__title`,`Market`.`region_id` AS `Market__region_id` FROM `vendors` LEFT JOIN `markets` `Market` ON `vendors`.`market_id` = `Market`.`id` JOIN goods ON goods.vendor_id = vendors.id AND goods.kind = ? WHERE Market.title = ? AND `vendors`.`deleted_at` IS NULL GROUP BY `vendors`.`id`
SELECT `vendors`.`id`,`vendors`.`created_at`,`vendors`.`updated_at`,`vendors`.`deleted_at`,`vendors`.`name`,`vendors`.`level`,`vendors`.`active`,`vendors`.`market_id`,`Market`.`id` AS `Market__id`,`Market`.`title` AS `Market__title`,`Market`.`region_id` AS `Market__region_id` FROM `vendors` LEFT JOIN `markets` `Market` ON `vendors`.`market_id` = `Market`.`id` WHERE Market.title = ? AND `vendors`.`deleted_at` IS NULL
SELECT count(*) FROM `vendors` LEFT JOIN `markets` `Market` ON `vendors`.`market_id` = `Market`.`id` WHERE `vendors`.`deleted_at` IS NULL
-- Checks.Labelled
SELECT * FROM `goods` WHERE `goods`.`vendor_id` = ?
SELECT * FROM `vendors` WHERE `vendors`.`deleted_at` IS NULL
UPDATE c SET n = 1
UPDATE d SET n = 1
-- Checks.Leak
SELECT * FROM `memos` WHERE id > ? AND text = ? AND `memos`.`deleted_at` IS NULL AND text = ? ORDER BY id LIMIT ?
SELECT * FROM `memos` WHERE id > ? AND text = ? AND `memos`.`deleted_at` IS NULL ORDER BY id
-- Checks.Like
SELECT * FROM `memos` WHERE (text LIKE ? OR id = ?) AND id > ? AND `memos`.`deleted_at` IS NULL ORDER BY id desc 
SELECT * FROM `memos` WHERE id > ? AND `memos`.`deleted_at` IS NULL ORDER BY id desc 
-- Checks.LoadSave
INSERT INTO `memos` (`text`,`created_at`,`updated_at`,`deleted_at`,`id`) VALUES (?,?,?,?,?) ON DUPLICATE KEY UPDATE `updated_at`=?,`text`=VALUES(`text`),`deleted_at`=VALUES(`deleted_at`)
SELECT * FROM `memos` WHERE `memos`.`id` = ? AND `memos`.`deleted_at` IS NULL ORDER BY `memos`.`id` LIMIT ?
UPDATE `memos` SET `text`=?,`created_at`=?,`updated_at`=?,`deleted_at`=? WHERE `memos`.`deleted_at` IS NULL AND `id` = ?
-- Checks.Loaded
DELETE FROM `crates` WHERE `crates`.`id` = ?
INSERT INTO `crates` (`code`,`amount`,`id`) VALUES (?,?,?) ON DUPLICATE KEY UPDATE `code`=VALUES(`code`),`amount`=VALUES(`amount`)
SELECT * FROM `crates` WHERE `crates`.`id` = ? ORDER BY `crates`.`id` LIMIT ?
UPDATE `crates` SET `code`=?,`amount`=? WHERE `id` = ?
-- Checks.Local
DELETE FROM `clerks` WHERE `clerks`.`id` = ?
SELECT * FROM `clerks` WHERE `clerks`.`id` = ? ORDER BY `clerks`.`id` LIMIT ?
UPDATE `clerks` SET `name`=? WHERE `id` = ?
-- Checks.Lock
SELECT * FROM `memos` WHERE `memos`.`id` = ? AND `memos`.`deleted_at` IS NULL ORDER BY `memos`.`id` LIMIT ? FOR UPDATE
-- Checks.Loop
INSERT INTO `entries` (`text`) VALUES (?)
SELECT 'done'
SELECT * FROM `goods`
-- Checks.LoopCreate
INSERT INTO `vendors` (`created_at`,`updated_at`,`deleted_at`,`name`,`level`,`active`,`market_id`) VALUES (?,?,?,?,?,?,?)
UPDATE `vendors` SET `level`=? WHERE `vendors`.`deleted_at` IS NULL AND `id` = ?
-- Checks.Loops
SELECT * FROM `goods` WHERE id <> ? AND id <> ?
UPDATE tried SET n = 1
-- Checks.Map
SELECT * FROM `vendors` WHERE (`vendors`.`market_id` = ? AND `vendors`.`name` = ?) AND `vendors`.`deleted_at` IS NULL
SELECT * FROM `vendors` WHERE `vendors`.`level` IN (?,?) AND `vendors`.`deleted_at` IS NULL
SELECT * FROM `vendors` WHERE `vendors`.`market_id` IS NULL AND `vendors`.`deleted_at` IS NULL
SELECT * FROM `vendors` WHERE `vendors`.`name` = ? AND `vendors`.`deleted_at` IS NULL
-- Checks.MapInMap
UPDATE known SET n = 1
-- Checks.MapOfPlain
SELECT * FROM `memos` WHERE `memos`.`deleted_at` IS NULL
UPDATE `memos` SET `text`=?,`updated_at`=? WHERE `memos`.`deleted_at` IS NULL AND `id` = ?
-- Checks.MapOfRows
SELECT * FROM `vendors` WHERE `vendors`.`deleted_at` IS NULL
UPDATE `vendors` SET `level`=?,`updated_at`=? WHERE `vendors`.`deleted_at` IS NULL AND `id` = ?
-- Checks.ModelKey
UPDATE `memos` SET `text`=?,`updated_at`=? WHERE `memos`.`deleted_at` IS NULL AND `id` = ?
-- Checks.ModelReuse
SELECT * FROM `memos` WHERE text = ? AND `memos`.`deleted_at` IS NULL AND id > ?
SELECT count(*) FROM `memos` WHERE text = ? AND `memos`.`deleted_at` IS NULL
-- Checks.Named
SELECT * FROM `memos` WHERE `memos`.`id` = ? AND `memos`.`deleted_at` IS NULL ORDER BY `memos`.`id` LIMIT ?
UPDATE `memos` SET `text`=?,`updated_at`=? WHERE `memos`.`deleted_at` IS NULL AND `id` = ?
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
SELECT * FROM `memos` WHERE `memos`.`deleted_at` IS NULL
-- Checks.NoAssignShared
SELECT * FROM `memos` WHERE id > ? AND `memos`.`deleted_at` IS NULL
SELECT * FROM `memos` WHERE id > ? AND text = ? AND `memos`.`deleted_at` IS NULL
-- Checks.NumberStoresItself
UPDATE `visits` SET `page`=?,`updated_at`=? WHERE id = ?
-- Checks.OneBranch
SELECT * FROM `memos` WHERE `memos`.`deleted_at` IS NULL
SELECT * FROM `memos` WHERE text = ? AND `memos`.`deleted_at` IS NULL
-- Checks.OneDeeper
SELECT * FROM `memos` WHERE text = ? AND `memos`.`deleted_at` IS NULL ORDER BY id desc LIMIT ?
UPDATE `memos` SET `text`=?,`updated_at`=? WHERE `memos`.`deleted_at` IS NULL AND `id` = ?
UPDATE none SET n = 1
-- Checks.Open
INSERT INTO `markets` (`title`,`region_id`) VALUES (?,?) ON DUPLICATE KEY UPDATE `id`=`id`
INSERT INTO `markets` (`title`,`region_id`,`id`) VALUES (?,?,?) ON DUPLICATE KEY UPDATE `id`=`id`
UPDATE `vendors` SET `name`=?,`updated_at`=? WHERE `vendors`.`deleted_at` IS NULL AND `id` = ?
-- Checks.OpenPlain
INSERT INTO `markets` (`title`,`region_id`) VALUES (?,?) ON DUPLICATE KEY UPDATE `id`=`id`
INSERT INTO `markets` (`title`,`region_id`,`id`) VALUES (?,?,?) ON DUPLICATE KEY UPDATE `id`=`id`
UPDATE `vendors` SET `name`=?,`updated_at`=? WHERE `vendors`.`deleted_at` IS NULL AND `id` = ?
-- Checks.Options
SELECT * FROM `goods`
SELECT * FROM `goods` LIMIT ?
-- Checks.OrFlat
SELECT * FROM `vendors` WHERE (active = ? OR name = ?) AND `vendors`.`deleted_at` IS NULL
SELECT * FROM `vendors` WHERE active = ? AND `vendors`.`deleted_at` IS NULL
-- Checks.OrGroup
SELECT * FROM `vendors` WHERE active = ? AND (name = ? OR level = ?) AND `vendors`.`deleted_at` IS NULL
SELECT * FROM `vendors` WHERE active = ? AND name = ? AND `vendors`.`deleted_at` IS NULL
-- Checks.Pages
SELECT * FROM `goods` ORDER BY id
SELECT * FROM `goods` WHERE id > ? ORDER BY id
UPDATE pages SET n = 1
-- Checks.Param
SELECT * FROM `memos` WHERE `memos`.`deleted_at` IS NULL AND `memos`.`id` = ? ORDER BY `memos`.`id` LIMIT ?
SELECT * FROM `memos` WHERE `memos`.`deleted_at` IS NULL ORDER BY `memos`.`id` LIMIT ?
-- Checks.PointerZero
SELECT * FROM `vendors` WHERE (`vendors`.`level` = ? AND `vendors`.`active` = ?) AND `vendors`.`deleted_at` IS NULL
SELECT * FROM `vendors` WHERE `vendors`.`deleted_at` IS NULL
UPDATE `vendors` SET `updated_at`=?,`level`=?,`market_id`=? WHERE id = 1 AND `vendors`.`deleted_at` IS NULL
UPDATE `vendors` SET `updated_at`=?,`market_id`=? WHERE id = 1 AND `vendors`.`deleted_at` IS NULL
-- Checks.PreloadSave
INSERT INTO `goods` (`vendor_id`,`kind`,`age`,`id`) VALUES (?,?,?,?) ON DUPLICATE KEY UPDATE `vendor_id`=VALUES(`vendor_id`)
INSERT INTO `vendors` (`created_at`,`updated_at`,`deleted_at`,`name`,`level`,`active`,`market_id`,`id`) VALUES (?,?,?,?,?,?,?,?) ON DUPLICATE KEY UPDATE `updated_at`=?,`deleted_at`=VALUES(`deleted_at`),`name`=VALUES(`name`),`level`=VALUES(`level`),`active`=VALUES(`active`),`market_id`=VALUES(`market_id`)
SELECT * FROM `goods` WHERE `goods`.`vendor_id` = ?
SELECT * FROM `vendors` WHERE `vendors`.`id` = ? AND `vendors`.`deleted_at` IS NULL ORDER BY `vendors`.`id` LIMIT ?
UPDATE `vendors` SET `created_at`=?,`updated_at`=?,`deleted_at`=?,`name`=?,`level`=?,`active`=?,`market_id`=? WHERE `vendors`.`deleted_at` IS NULL AND `id` = ?
-- Checks.PreloadSaveOne
INSERT INTO `licenses` (`vendor_id`,`serial`,`id`) VALUES (?,?,?) ON DUPLICATE KEY UPDATE `vendor_id`=VALUES(`vendor_id`)
INSERT INTO `vendors` (`created_at`,`updated_at`,`deleted_at`,`name`,`level`,`active`,`market_id`,`id`) VALUES (?,?,?,?,?,?,?,?) ON DUPLICATE KEY UPDATE `updated_at`=?,`deleted_at`=VALUES(`deleted_at`),`name`=VALUES(`name`),`level`=VALUES(`level`),`active`=VALUES(`active`),`market_id`=VALUES(`market_id`)
SELECT * FROM `licenses` WHERE `licenses`.`vendor_id` = ?
SELECT * FROM `vendors` WHERE `vendors`.`id` = ? AND `vendors`.`deleted_at` IS NULL ORDER BY `vendors`.`id` LIMIT ?
UPDATE `vendors` SET `created_at`=?,`updated_at`=?,`deleted_at`=?,`name`=?,`level`=?,`active`=?,`market_id`=? WHERE `vendors`.`deleted_at` IS NULL AND `id` = ?
-- Checks.PreloadUpdateOne
INSERT INTO `goods` (`vendor_id`,`kind`,`age`,`id`) VALUES (?,?,?,?) ON DUPLICATE KEY UPDATE `vendor_id`=VALUES(`vendor_id`)
SELECT * FROM `goods` WHERE `goods`.`vendor_id` = ?
SELECT * FROM `vendors` WHERE `vendors`.`id` = ? AND `vendors`.`deleted_at` IS NULL ORDER BY `vendors`.`id` LIMIT ?
UPDATE `vendors` SET `level`=?,`updated_at`=? WHERE `vendors`.`deleted_at` IS NULL AND `id` = ?
-- Checks.PreloadUpdates
INSERT INTO `goods` (`vendor_id`,`kind`,`age`,`id`) VALUES (?,?,?,?) ON DUPLICATE KEY UPDATE `vendor_id`=VALUES(`vendor_id`)
SELECT * FROM `goods` WHERE `goods`.`vendor_id` = ?
SELECT * FROM `vendors` WHERE `vendors`.`id` = ? AND `vendors`.`deleted_at` IS NULL ORDER BY `vendors`.`id` LIMIT ?
UPDATE `vendors` SET `updated_at`=?,`level`=? WHERE `vendors`.`deleted_at` IS NULL AND `id` = ?
-- Checks.Promoted
INSERT INTO `crates` (`code`,`amount`) VALUES (?,?)
INSERT INTO `crates` (`code`,`amount`,`id`) VALUES (?,?,?) ON DUPLICATE KEY UPDATE `code`=VALUES(`code`),`amount`=VALUES(`amount`)
UPDATE `crates` SET `code`=?,`amount`=? WHERE `id` = ?
-- Checks.PromotedParam
INSERT INTO `crates` (`code`,`amount`) VALUES (?,?)
INSERT INTO `crates` (`code`,`amount`,`id`) VALUES (?,?,?) ON DUPLICATE KEY UPDATE `code`=VALUES(`code`),`amount`=VALUES(`amount`)
UPDATE `crates` SET `code`=?,`amount`=? WHERE `id` = ?
-- Checks.Recover
INSERT INTO `entries` (`text`) VALUES (?)
UPDATE fine SET n = 1
-- Checks.Restore
UPDATE `memos` SET `deleted_at`=?,`updated_at`=? WHERE id = ?
UPDATE `memos` SET `text`=CONCAT(text, ?) WHERE id = ? AND `memos`.`deleted_at` IS NULL
-- Checks.Rows
SELECT * FROM `goods` WHERE age > 1
UPDATE each SET n = 1
-- Checks.SamePointer
UPDATE `memos` SET `text`=?,`updated_at`=? WHERE `memos`.`deleted_at` IS NULL AND `id` = ?
-- Checks.SameVariable
SELECT * FROM `goods` WHERE `goods`.`id` = ? AND `goods`.`id` = ? ORDER BY `goods`.`id` LIMIT ?
SELECT * FROM `goods` WHERE `goods`.`id` = ? ORDER BY `goods`.`id` LIMIT ?
-- Checks.SameVariableTwice
SELECT * FROM `goods` WHERE `goods`.`id` = ? AND `goods`.`id` = ? ORDER BY `goods`.`id` LIMIT ?
SELECT * FROM `goods` WHERE `goods`.`id` = ? ORDER BY `goods`.`id` LIMIT ?
-- Checks.SaveList
INSERT INTO `memos` (`text`,`created_at`,`updated_at`,`deleted_at`,`id`) VALUES (?,?,?,?,?),(?,?,?,?,?) ON DUPLICATE KEY UPDATE `updated_at`=?,`text`=VALUES(`text`),`deleted_at`=VALUES(`deleted_at`)
-- Checks.SaveThen
INSERT INTO `vendors` (`created_at`,`updated_at`,`deleted_at`,`name`,`level`,`active`,`market_id`) VALUES (?,?,?,?,?,?,?)
UPDATE `vendors` SET `level`=?,`updated_at`=? WHERE `vendors`.`deleted_at` IS NULL AND `id` = ?
-- Checks.Scoped
SELECT * FROM `goods` WHERE age < ?
SELECT * FROM `goods` WHERE age < ? AND kind = ?
SELECT count(*) FROM `goods` WHERE age < ?
-- Checks.Scopes
SELECT * FROM `goods` LIMIT ?
SELECT * FROM `goods` LIMIT ? OFFSET ?
SELECT * FROM `goods` WHERE age > ? LIMIT ?
SELECT * FROM `goods` WHERE age > ? LIMIT ? OFFSET ?
-- Checks.SeenBefore
UPDATE again SET n = 1
UPDATE once SET n = 1
-- Checks.Session
SELECT * FROM `memos` WHERE id > ? AND text = ? AND `memos`.`deleted_at` IS NULL
SELECT * FROM `memos` WHERE id > ? AND text = ? AND `memos`.`deleted_at` IS NULL ORDER BY id
-- Checks.Sessions
INSERT INTO `watcheds` (`text`,`hits`) VALUES (?,?)
SELECT * FROM `memos` WHERE `memos`.`deleted_at` IS NULL
SELECT * FROM `memos` WHERE id > 1 AND `memos`.`deleted_at` IS NULL
UPDATE `memos` SET `text`=?,`updated_at`=? WHERE `memos`.`deleted_at` IS NULL
-- Checks.SetThenSave
INSERT INTO `goods` (`vendor_id`,`kind`,`age`) VALUES (?,?,?) ON DUPLICATE KEY UPDATE `vendor_id`=VALUES(`vendor_id`)
INSERT INTO `goods` (`vendor_id`,`kind`,`age`,`id`) VALUES (?,?,?,?) ON DUPLICATE KEY UPDATE `vendor_id`=VALUES(`vendor_id`)
INSERT INTO `vendors` (`created_at`,`updated_at`,`deleted_at`,`name`,`level`,`active`,`market_id`,`id`) VALUES (?,?,?,?,?,?,?,?) ON DUPLICATE KEY UPDATE `updated_at`=?,`deleted_at`=VALUES(`deleted_at`),`name`=VALUES(`name`),`level`=VALUES(`level`),`active`=VALUES(`active`),`market_id`=VALUES(`market_id`)
SELECT * FROM `vendors` WHERE `vendors`.`id` = ? AND `vendors`.`deleted_at` IS NULL ORDER BY `vendors`.`id` LIMIT ?
UPDATE `vendors` SET `created_at`=?,`updated_at`=?,`deleted_at`=?,`name`=?,`level`=?,`active`=?,`market_id`=? WHERE `vendors`.`deleted_at` IS NULL AND `id` = ?
-- Checks.Setting
INSERT INTO `settings` (`once`,`data`,`stamp`,`amount`) VALUES (?,?,?,?)
INSERT INTO `settings` (`once`,`data`,`stamp`,`amount`,`id`) VALUES (?,?,?,?,?) ON DUPLICATE KEY UPDATE `stamp`=?,`data`=VALUES(`data`),`amount`=VALUES(`amount`)
UPDATE `settings` SET `amount`=?,`stamp`=? WHERE `id` = ?
UPDATE `settings` SET `data`=?,`stamp`=?,`amount`=?,`kind`=? WHERE `id` = ?
-- Checks.Short
SELECT * FROM `memos` WHERE `id` IN (?,?) AND `memos`.`deleted_at` IS NULL
SELECT * FROM `memos` WHERE `memos`.`id` = ? AND `memos`.`deleted_at` IS NULL
SELECT * FROM `memos` WHERE `memos`.`id` IN (?,?) AND `memos`.`deleted_at` IS NULL
SELECT * FROM `memos` WHERE `text` = ? AND `memos`.`deleted_at` IS NULL
-- Checks.Single
UPDATE `clerks` SET `name`=? WHERE `id` = ?
-- Checks.Small
SELECT DISTINCT `name` FROM `vendors` WHERE `vendors`.`deleted_at` IS NULL ORDER BY name
SELECT `name` FROM `vendors` WHERE `vendors`.`deleted_at` IS NULL
SELECT `vendors`.`id`,`vendors`.`created_at`,`vendors`.`updated_at`,`vendors`.`deleted_at`,`vendors`.`active`,`vendors`.`market_id` FROM `vendors` WHERE `vendors`.`deleted_at` IS NULL
SELECT `vendors`.`id`,`vendors`.`name` FROM `vendors` WHERE level = 1 AND `vendors`.`deleted_at` IS NULL
-- Checks.StartedBefore
UPDATE next SET n = 1
UPDATE start SET n = 1
-- Checks.StoresItself
INSERT INTO `signs` (`words`) VALUES (?)
-- Checks.Switch
SELECT * FROM `goods` ORDER BY age, kind
SELECT * FROM `goods` ORDER BY age, kind DESC
SELECT * FROM `goods` ORDER BY id
SELECT * FROM `goods` ORDER BY id DESC
SELECT * FROM `goods` ORDER BY id, kind
SELECT * FROM `goods` ORDER BY id, kind DESC
-- Checks.TextDecides
SELECT * FROM `goods` ORDER BY age DESC
SELECT * FROM `goods` ORDER BY id
SELECT * FROM `goods` ORDER BY kind DESC
SELECT 1 FROM goods
SELECT 1 FROM goods WHERE age > 1
-- Checks.Tx
INSERT INTO `entries` (`text`) VALUES (?)
UPDATE `memos` SET `text`=?,`updated_at`=? WHERE id = ? AND `memos`.`deleted_at` IS NULL
-- Checks.TxHelper
UPDATE in_tx SET n = 1
-- Checks.Unexported
INSERT INTO `envelopes` (`size`) VALUES (?)
SELECT * FROM `envelopes`
-- Checks.UpdatesNoModel
UPDATE `memos` SET `text`=?,`updated_at`=? WHERE `memos`.`deleted_at` IS NULL AND `id` = ?
-- Checks.UpdatesSelect
UPDATE `vendors` SET `updated_at`=?,`name`=?,`active`=? WHERE id = ? AND `vendors`.`deleted_at` IS NULL
-- Checks.UpdatesStruct
UPDATE `vendors` SET `updated_at`=? WHERE id = ? AND `vendors`.`deleted_at` IS NULL
UPDATE `vendors` SET `updated_at`=?,`active`=? WHERE id = ? AND `vendors`.`deleted_at` IS NULL
UPDATE `vendors` SET `updated_at`=?,`name`=? WHERE id = ? AND `vendors`.`deleted_at` IS NULL
UPDATE `vendors` SET `updated_at`=?,`name`=?,`active`=? WHERE id = ? AND `vendors`.`deleted_at` IS NULL
-- Checks.Upsert
INSERT INTO `memos` (`text`,`created_at`,`updated_at`,`deleted_at`) VALUES (?,?,?,?)
SELECT * FROM `memos` WHERE text = ? AND `memos`.`deleted_at` IS NULL ORDER BY `memos`.`id` LIMIT ?
UPDATE `memos` SET `deleted_at`=?,`text`=?,`updated_at`=? WHERE `memos`.`deleted_at` IS NULL AND `id` = ?
-- Checks.Validate
INSERT INTO `entries` (`text`) VALUES (?)
INSERT INTO `memos` (`text`,`created_at`,`updated_at`,`deleted_at`) VALUES (?,?,?,?)
-- Checks.ZeroInside
INSERT INTO `shelves` (`name`,`rack_id`) VALUES (?,?)
-- Checks.ZeroStruct
SELECT * FROM `vendors` WHERE (`vendors`.`name` = ? AND `vendors`.`level` = ?) AND `vendors`.`deleted_at` IS NULL
SELECT * FROM `vendors` WHERE `vendors`.`deleted_at` IS NULL
SELECT * FROM `vendors` WHERE `vendors`.`level` = ? AND `vendors`.`deleted_at` IS NULL
SELECT * FROM `vendors` WHERE `vendors`.`name` = ? AND `vendors`.`deleted_at` IS NULL
