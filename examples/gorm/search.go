package shop

import "gorm.io/gorm"

// Page counts and finds with the same query, so both have its conditions.
func Page(db *gorm.DB, status string) (orders []Order, count int64, err error) {
	query := db.Model(&Order{}).Where("total > ?", 0)
	if status != "" {
		query = query.Where("status = ?", status)
	}
	if err = query.Count(&count).Error; err != nil {
		return
	}
	err = query.Joins("Customer").Order("orders.id").Limit(20).Find(&orders).Error
	return
}

// Pay is refused by GORM for an order without a key.
func Pay(db *gorm.DB, order *Order) error {
	return db.Model(order).Omit("Customer").Update("status", "PAID").Error
}
