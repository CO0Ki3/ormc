package shop

import (
	"context"
	"fmt"
	"time"

	"gorm.io/gorm"
	"gorm.io/gorm/clause"
	"gorm.io/plugin/soft_delete"
)

// More has what is rare, or easy to get wrong.
type More struct {
	db *gorm.DB
}

func NewMore(db *gorm.DB) *More {
	return &More{db: db}
}

// Coupon is marked with the time of its deletion as a number.
type Coupon struct {
	ID        uint
	Code      string
	DeletedAt soft_delete.DeletedAt
}

// Voucher is marked with a flag and a time.
type Voucher struct {
	ID        string `gorm:"primaryKey"`
	Code      string
	IsDeleted soft_delete.DeletedAt `gorm:"softDelete:flag,DeletedAtField:DeletedAt"`
	DeletedAt time.Time
}

// BeforeCreate gives the voucher a key.
func (v *Voucher) BeforeCreate(tx *gorm.DB) error {
	if v.ID == "" {
		v.ID = fmt.Sprintf("v-%d", time.Now().Unix())
	}
	return nil
}

func (m *More) PluginFind() (coupons []Coupon, err error) {
	err = m.db.Where("code = ?", "a").Or("code = ?", "b").Find(&coupons).Error
	return
}

func (m *More) PluginDelete(id uint) error {
	return m.db.Where("id = ?", id).Delete(&Coupon{}).Error
}

func (m *More) PluginFlag() error {
	return m.db.Delete(&Voucher{}, "code = ?", "a").Error
}

func (m *More) PluginUpdate() error {
	return m.db.Model(&Coupon{}).Where("id = ?", 1).Update("code", "a").Error
}

func (m *More) Hook(code string) error {
	return m.db.Create(&Voucher{Code: code}).Error
}

func (m *More) SaveHook() error {
	return m.db.Save(&Voucher{Code: "a"}).Error
}

// CollectedKeys asks with the keys that a loop collects.
func (m *More) CollectedKeys() (lines []OrderLine, err error) {
	var orders []Order
	if err = m.db.Find(&orders).Error; err != nil {
		return
	}
	var ids []uint
	for _, order := range orders {
		ids = append(ids, order.ID)
	}
	err = m.db.Where("order_id IN ?", ids).Find(&lines).Error
	return
}

func (m *More) CollectedRows(count int) error {
	lines := []OrderLine{{SKU: "first"}}
	for i := 0; i < count; i++ {
		lines = append(lines, OrderLine{SKU: "a", Quantity: i})
	}
	return m.db.Create(&lines).Error
}

func (m *More) TypedList() (orders []Order, err error) {
	statuses := []OrderStatus{Paid, Shipped}
	err = m.db.Where("status IN ?", statuses).Where("status", statuses).Find(&orders).Error
	return
}

func (m *More) NestedJoin() (lines []OrderLine, err error) {
	err = m.db.Joins("Order").Joins("Order.Customer").Where("Order__Customer.name = ?", "a").Find(&lines).Error
	return
}

func (m *More) PreloadOfJoin() (orders []Order, err error) {
	err = m.db.Joins("Customer").Preload("Customer.Profile").Preload("Lines", "quantity > ?", 1).Find(&orders).Error
	return
}

func (m *More) PreloadNestedCondition() (customers []Customer, err error) {
	err = m.db.Preload("Orders.Lines", func(db *gorm.DB) *gorm.DB {
		return db.Order("sku")
	}).Find(&customers).Error
	return
}

func (m *More) PreloadUnscoped() (customers []Customer, err error) {
	err = m.db.Unscoped().Preload("Orders").Find(&customers).Error
	return
}

// UpdateLoaded writes the fields that are not zero, and finds the row by its key.
func (m *More) UpdateLoaded(note string) error {
	var order Order
	if err := m.db.First(&order, 1).Error; err != nil {
		return err
	}
	return m.db.Model(&order).Updates(&Order{Note: note, Status: Shipped}).Error
}

func (m *More) UpdatePointer(total int64) error {
	order := &Order{ID: 1, Total: total}
	return m.db.Updates(order).Error
}

func (m *More) UpdateOmit() error {
	return m.db.Model(&Order{}).Omit("total", "UpdatedAt").Where("id = ?", 1).
		Updates(map[string]any{"total": 1, "status": Paid}).Error
}

func (m *More) UpdateSelectMap() error {
	return m.db.Model(&Order{}).Select("status").Where("id = ?", 1).
		Updates(map[string]any{"total": 1, "status": Paid}).Error
}

func (m *More) UpdateColumnsStruct() error {
	return m.db.Model(&Order{}).Where("id = ?", 1).UpdateColumns(Order{Total: 3}).Error
}

func (m *More) SaveSelected() error {
	return m.db.Select("Status", "Total").Save(&Order{ID: 1, Status: Paid}).Error
}

func (m *More) SaveOne() error {
	return m.db.Create(&Customer{Name: "a", Profile: &Profile{Motto: "b"}}).Error
}

func (m *More) CountAfterFind() (count int64, err error) {
	var orders []Order
	err = m.db.Model(&Order{}).Where("total > ?", 1).Limit(5).Offset(5).Find(&orders).
		Offset(-1).Limit(-1).Count(&count).Error
	return
}

func (m *More) NotStruct() (orders []Order, err error) {
	err = m.db.Not(Order{Status: Paid, CustomerID: 1}).Not([]uint{1, 2}).Find(&orders).Error
	return
}

func (m *More) NotText() (orders []Order, err error) {
	err = m.db.Not("status = ? OR total = ?", Paid, 1).Not("remark", "a").Find(&orders).Error
	return
}

func (m *More) OrFirst() (orders []Order, err error) {
	err = m.db.Or("status = ?", Paid).Where("total > ?", 1).Find(&orders).Error
	return
}

func (m *More) OrMap() (orders []Order, err error) {
	err = m.db.Where("total > ?", 1).Or(map[string]any{"status": Paid, "remark": "a"}).Find(&orders).Error
	return
}

func (m *More) GroupOfGroups() (orders []Order, err error) {
	err = m.db.Where(
		m.db.Where("status = ?", Paid).Where(m.db.Where("total > ?", 1).Or("total < ?", -1)),
	).Or(m.db.Where("remark = ?", "a").Where("customer_id = ?", 1)).Find(&orders).Error
	return
}

func (m *More) ClauseConditions() (orders []Order, err error) {
	err = m.db.Clauses(clause.Where{Exprs: []clause.Expression{
		clause.Or(clause.Eq{Column: "status", Value: Paid}, clause.Gte{Column: "total", Value: 1}),
		clause.Neq{Column: "remark", Value: "a"},
		clause.Like{Column: "remark", Value: "a%"},
	}}).Find(&orders).Error
	return
}

func (m *More) OrderByMany() (orders []Order, err error) {
	err = m.db.Clauses(clause.OrderBy{Columns: []clause.OrderByColumn{
		{Column: clause.Column{Name: "total"}, Desc: true},
		{Column: clause.Column{Table: "orders", Name: "id"}},
	}}).Find(&orders).Error
	return
}

func (m *More) SelectSubquery() (rows []OrderRow, err error) {
	total := m.db.Model(&OrderLine{}).Select("SUM(quantity)").Where("order_id = orders.id")
	err = m.db.Model(&Order{}).Select("id, (?) AS total", total).Where("status = ?", Paid).Scan(&rows).Error
	return
}

func (m *More) JoinSubquery() (rows []OrderRow, err error) {
	part := m.db.Model(&OrderLine{}).Select("order_id").Where("quantity > ?", 5).Group("order_id")
	err = m.db.Table("orders").Joins("JOIN (?) AS big ON big.order_id = orders.id", part).
		Where("orders.total > ?", 1).Find(&rows).Error
	return
}

func (m *More) HavingTwice() (counts []StatusCount, err error) {
	err = m.db.Model(&Order{}).Select("status", "count(*) AS count").Group("status").Group("customer_id").
		Having("count(*) > ?", 1).Having("sum(total) > ? OR sum(total) < ?", 1, 2).Find(&counts).Error
	return
}

func (m *More) LimitedDelete() error {
	return m.db.Where("quantity = ?", 0).Order("id").Limit(10).Delete(&OrderLine{}).Error
}

func (m *More) ModelDelete(id uint) error {
	return m.db.Model(&Order{ID: id}).Where("status = ?", Placed).Delete(&Order{}).Error
}

func (m *More) SchemaTable() (rows []OrderRow, err error) {
	err = m.db.Table("archive.orders").Where("total > ?", 1).Find(&rows).Error
	return
}

// Shadowed changes the first query, since it goes on with it.
func (m *More) Shadowed(status OrderStatus) (orders []Order, err error) {
	query := m.db.Model(&Order{})
	if status != "" {
		query := query.Where("status = ?", status)
		query.Where("total > ?", 1)
	}
	err = query.Find(&orders).Error
	return
}

func (m *More) byEmail(email string) (*Customer, error) {
	var customer Customer
	if err := m.db.Where("email = ?", email).First(&customer).Error; err != nil {
		return nil, err
	}
	return &customer, nil
}

// CreateOnce does not look at the error, only at what it found.
func (m *More) CreateOnce(email string) error {
	old, _ := m.byEmail(email)
	if old != nil {
		return nil
	}
	return m.db.Create(&Coupon{Code: email}).Error
}

// Within runs what it gets, unless it is too late.
func Within(ctx context.Context, work func(context.Context) error) error {
	if err := ctx.Err(); err != nil {
		return err
	}
	return work(ctx)
}

func (m *More) GivenAway(ctx context.Context, id uint) (coupon Coupon, err error) {
	err = Within(ctx, func(ctx context.Context) error {
		return m.db.WithContext(ctx).First(&coupon, id).Error
	})
	return
}

// SecondTry goes on with the structure that the first query left as it was.
func (m *More) SecondTry(email string) (customer Customer, err error) {
	if m.db.Where("email = ?", email).First(&customer).Error == nil {
		return customer, fmt.Errorf("customer %d is there", customer.ID)
	}
	err = m.db.Where("name = ?", email).First(&customer).Error
	return
}

// Lock has methods although it is only a number.
type Lock uint8

const (
	Shared Lock = iota
	Exclusive
)

func (l Lock) on(db *gorm.DB) *gorm.DB {
	if l == Exclusive {
		return db.Clauses(clause.Locking{Strength: "UPDATE"})
	}
	return db
}

func (m *More) Locked(id uint) (coupon Coupon, err error) {
	err = Exclusive.on(m.db).First(&coupon, id).Error
	return
}

func (m *More) NotLocked(id uint) (coupon Coupon, err error) {
	err = Shared.on(m.db).First(&coupon, id).Error
	return
}
