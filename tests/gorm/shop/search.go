package shop

import (
	"context"
	"fmt"
	"strings"

	"gorm.io/gorm"
)

// Search has queries whose shape depends on their arguments.
type Search struct {
	db *gorm.DB
}

func NewSearch(db *gorm.DB) *Search {
	return &Search{db: db}
}

type OrderFilter struct {
	Status     OrderStatus
	CustomerID uint
	Text       string
}

func (s *Search) ByName(name string) ([]Customer, error) {
	var customers []Customer
	db := s.db
	if name != "" {
		db = db.Where("name = ?", name)
	}
	err := db.Find(&customers).Error
	return customers, err
}

func (s *Search) ByTwo(name string, email *string) (customers []Customer, err error) {
	query := s.db.Model(&Customer{})
	if name != "" {
		query = query.Where("name LIKE ?", "%"+name+"%")
	}
	if email != nil {
		query = query.Where("email = ?", *email)
	}
	err = query.Order("id DESC").Find(&customers).Error
	return
}

func (s *Search) Page(filter OrderFilter, page, size int) ([]Order, int64, error) {
	var orders []Order
	var total int64
	query := s.db.Model(&Order{})
	if filter.Status != "" {
		query = query.Where("status = ?", filter.Status)
	}
	if filter.CustomerID > 0 {
		query = query.Where("customer_id = ?", filter.CustomerID)
	}
	if err := query.Count(&total).Error; err != nil {
		return nil, 0, err
	}
	err := query.Preload("Lines").Offset((page - 1) * size).Limit(size).Find(&orders).Error
	return orders, total, err
}

func (s *Search) ByStruct(filter OrderFilter) ([]Order, error) {
	var orders []Order
	err := s.db.Where(&Order{Status: filter.Status, CustomerID: filter.CustomerID, Note: filter.Text}).Find(&orders).Error
	return orders, err
}

func (s *Search) ByMap(filter OrderFilter) ([]Order, error) {
	var orders []Order
	conditions := map[string]any{}
	if filter.Status != "" {
		conditions["status"] = filter.Status
	}
	if filter.CustomerID != 0 {
		conditions["customer_id"] = filter.CustomerID
	}
	err := s.db.Where(conditions).Find(&orders).Error
	return orders, err
}

func (s *Search) ByIDs(ids []uint) ([]Order, error) {
	var orders []Order
	err := s.db.Where("id IN ?", ids).Find(&orders).Error
	return orders, err
}

func (s *Search) ByIDsIfAny(ids []uint) ([]Order, error) {
	var orders []Order
	query := s.db
	if len(ids) > 0 {
		query = query.Where("id IN (?)", ids)
	}
	return orders, query.Find(&orders).Error
}

func (s *Search) BySwitch(kind string, status OrderStatus) ([]Order, error) {
	var orders []Order
	query := s.db.Where("total > ?", 0)
	switch kind {
	case "a":
		query = query.Where("status = ?", status)
	default:
		query = query.Where("status <> ?", status)
	}
	return orders, query.Find(&orders).Error
}

func (s *Search) Sorted(sort string, descending bool) ([]Order, error) {
	column := "created_at"
	if sort == "a" {
		column = "total"
	}
	if descending {
		column += " DESC"
	}
	var orders []Order
	return orders, s.db.Order(column).Find(&orders).Error
}

func (s *Search) SortedByFormat(descending bool) ([]Order, error) {
	direction := "asc"
	if descending {
		direction = "desc"
	}
	var orders []Order
	return orders, s.db.Order(fmt.Sprintf("total %s, id %s", direction, direction)).Find(&orders).Error
}

func (s *Search) JoinIfNeeded(email string) ([]Order, error) {
	var orders []Order
	query := s.db.Model(&Order{})
	if email != "" {
		query = query.
			Joins("JOIN customers ON customers.id = orders.customer_id").
			Where("customers.email = ?", email)
	}
	return orders, query.Find(&orders).Error
}

// InLoop has one condition for each word.
func (s *Search) InLoop() ([]Order, error) {
	var orders []Order
	query := s.db
	for _, word := range []string{"a", "b"} {
		query = query.Where("remark LIKE ?", "%"+word+"%")
	}
	return orders, query.Find(&orders).Error
}

// OrInLoop has one alternative for each key.
func (s *Search) OrInLoop(ids []uint) ([]Order, error) {
	var orders []Order
	query := s.db.Where("total > ?", 1)
	for _, id := range ids {
		query = query.Or("id = ?", id)
	}
	return orders, query.Find(&orders).Error
}

// Joined puts the conditions into one text.
func (s *Search) Joined(name string, active *bool) ([]Customer, error) {
	conditions := []string{"id > ?"}
	args := []any{0}
	if name != "" {
		conditions = append(conditions, "name = ?")
		args = append(args, name)
	}
	if active != nil {
		conditions = append(conditions, "active = ?")
		args = append(args, *active)
	}
	var customers []Customer
	err := s.db.Where(strings.Join(conditions, " AND "), args...).Find(&customers).Error
	return customers, err
}

func WithStatus(status OrderStatus) func(*gorm.DB) *gorm.DB {
	return func(db *gorm.DB) *gorm.DB {
		if status == "" {
			return db
		}
		return db.Where("status = ?", status)
	}
}

func Paginate(page, size int) func(db *gorm.DB) *gorm.DB {
	return func(db *gorm.DB) *gorm.DB {
		if page <= 0 {
			page = 1
		}
		if size <= 0 {
			size = 10
		}
		return db.Offset((page - 1) * size).Limit(size)
	}
}

func Expensive(db *gorm.DB) *gorm.DB {
	return db.Where("total > ?", 1000)
}

func (s *Search) Scoped(status OrderStatus, page int) ([]Order, error) {
	var orders []Order
	err := s.db.Scopes(WithStatus(status), Expensive, Paginate(page, 20)).Find(&orders).Error
	return orders, err
}

func (s *Search) base(ctx context.Context) *gorm.DB {
	return s.db.WithContext(ctx).Model(&Order{})
}

func applyFilter(db *gorm.DB, filter OrderFilter) *gorm.DB {
	if filter.Status != "" {
		db = db.Where("orders.status = ?", filter.Status)
	}
	if filter.Text != "" {
		like := "%" + filter.Text + "%"
		db = db.Where("orders.remark LIKE ? OR orders.status LIKE ?", like, like)
	}
	return db
}

func (s *Search) ByHelpers(ctx context.Context, filter OrderFilter) ([]Order, error) {
	var orders []Order
	err := applyFilter(s.base(ctx), filter).Order("orders.id").Find(&orders).Error
	return orders, err
}

// DroppedResult changes a query that has a condition already, but not one that has none.
func (s *Search) DroppedResult(name string) ([]Customer, error) {
	var first, second []Customer
	fresh := s.db
	started := s.db.Where("active = ?", true)
	if name != "" {
		fresh.Where("name = ?", name)
		started.Where("name = ?", name)
	}
	if err := fresh.Find(&first).Error; err != nil {
		return nil, err
	}
	return second, started.Find(&second).Error
}

func (s *Search) GroupedOr(text string, paid bool) ([]Order, error) {
	var orders []Order
	either := s.db.Where("remark = ?", text)
	if paid {
		either = either.Or("status = ?", Paid)
	}
	return orders, s.db.Where("total > 0").Where(either).Find(&orders).Error
}

func (s *Search) LimitIfPositive(limit int) ([]Order, error) {
	var orders []Order
	query := s.db.Order("id")
	if limit > 0 {
		query = query.Limit(limit)
	}
	return orders, query.Find(&orders).Error
}

// AnyLimit gives the limit as it is. A negative one means none.
func (s *Search) AnyLimit(limit int) ([]Order, error) {
	var orders []Order
	return orders, s.db.Limit(limit).Offset(limit).Find(&orders).Error
}

func (s *Search) WithDeleted(all bool) ([]Order, error) {
	var orders []Order
	query := s.db
	if all {
		query = query.Unscoped()
	}
	return orders, query.Find(&orders).Error
}

func (s *Search) PreloadIf(lines bool) (*Order, error) {
	var order Order
	query := s.db.Where("id = ?", 1)
	if lines {
		query = query.Preload("Lines")
	}
	if err := query.First(&order).Error; err != nil {
		return nil, err
	}
	return &order, nil
}

func (s *Search) RawIf(status OrderStatus) ([]OrderRow, error) {
	var rows []OrderRow
	sql := "SELECT id, total FROM orders WHERE deleted_at IS NULL"
	var args []any
	if status != "" {
		sql += " AND status = ?"
		args = append(args, status)
	}
	return rows, s.db.Raw(sql, args...).Scan(&rows).Error
}
