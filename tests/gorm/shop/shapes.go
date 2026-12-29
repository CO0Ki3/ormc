package shop

import (
	"context"
	"errors"

	"gorm.io/gorm"
	"gorm.io/gorm/clause"
)

// Shapes has a query for each thing that GORM can say.
type Shapes struct {
	db *gorm.DB
}

func NewShapes(db *gorm.DB) *Shapes {
	return &Shapes{db: db}
}

// ---- one row

func (s *Shapes) First() (order Order, err error) {
	err = s.db.First(&order).Error
	return
}

func (s *Shapes) Take() (order Order, err error) {
	err = s.db.Take(&order).Error
	return
}

func (s *Shapes) Last() (order Order, err error) {
	err = s.db.Last(&order).Error
	return
}

// FirstByID looks for the key even if it is zero.
func (s *Shapes) FirstByID(id uint) (*Order, error) {
	var order Order
	if err := s.db.First(&order, id).Error; err != nil {
		return nil, err
	}
	return &order, nil
}

func (s *Shapes) FirstByText(id uint) (*Order, error) {
	var order Order
	err := s.db.First(&order, "id = ?", id).Error
	if errors.Is(err, gorm.ErrRecordNotFound) {
		return nil, nil
	}
	return &order, err
}

// FirstByTextKey needs a condition, since the key is no number.
func (s *Shapes) FirstByTextKey(code string) (tag Tag, err error) {
	err = s.db.First(&tag, "code = ?", code).Error
	return
}

// FirstOfFilled finds any order if the key is zero.
func (s *Shapes) FirstOfFilled(id uint) (*Order, error) {
	order := Order{ID: id}
	err := s.db.First(&order).Error
	return &order, err
}

func (s *Shapes) FirstOrdered() (order Order, err error) {
	err = s.db.Order("total DESC").First(&order).Error
	return
}

func (s *Shapes) FirstWithoutKey() (row OrderRow, err error) {
	err = s.db.Model(&Order{}).First(&row).Error
	return
}

func (s *Shapes) FindOne() (order Order, err error) {
	err = s.db.Limit(1).Find(&order).Error
	return
}

// ---- many rows

func (s *Shapes) Find() (orders []Order, err error) {
	err = s.db.Find(&orders).Error
	return
}

func (s *Shapes) FindByKeys(ids []uint) (orders []Order, err error) {
	err = s.db.Find(&orders, ids).Error
	return
}

func (s *Shapes) FindInline(status OrderStatus) (orders []Order, err error) {
	err = s.db.Find(&orders, "status = ? AND total > ?", status, 1).Error
	return
}

func (s *Shapes) FindInlineStruct(status OrderStatus) (orders []Order, err error) {
	err = s.db.Find(&orders, Order{Status: status}).Error
	return
}

func (s *Shapes) FindOtherTable() (reviews []Review, err error) {
	err = s.db.Find(&reviews).Error
	return
}

func (s *Shapes) FindPart() (rows []OrderRow, err error) {
	err = s.db.Model(&Order{}).Find(&rows).Error
	return
}

func (s *Shapes) FindMaps() ([]map[string]any, error) {
	var rows []map[string]any
	return rows, s.db.Table("orders").Find(&rows).Error
}

func (s *Shapes) InBatches() error {
	var orders []Order
	return s.db.Where("total > ?", 1).FindInBatches(&orders, 1, func(tx *gorm.DB, batch int) error {
		if batch > 1 {
			return errors.New("enough")
		}
		return nil
	}).Error
}

// ---- conditions

func (s *Shapes) WhereTwice() (orders []Order, err error) {
	err = s.db.Where("status = ?", Paid).Where("total > ?", 1).Find(&orders).Error
	return
}

func (s *Shapes) WhereOrInText() (orders []Order, err error) {
	err = s.db.Where("status = ? OR total > ?", Paid, 1).Where("customer_id = ?", 1).Find(&orders).Error
	return
}

func (s *Shapes) WhereOr() (orders []Order, err error) {
	err = s.db.Where("status = ?", Paid).Or("status = ?", Shipped).Find(&orders).Error
	return
}

func (s *Shapes) WhereAndOr() (orders []Order, err error) {
	err = s.db.Where("status = ?", Paid).Where("total > 1").Or(&Order{CustomerID: 1, Status: Shipped}).Find(&orders).Error
	return
}

func (s *Shapes) WhereNot() (orders []Order, err error) {
	err = s.db.Not("status = ?", Paid).Not(map[string]any{"total": []int{1, 2}}).Find(&orders).Error
	return
}

func (s *Shapes) WhereMap() (orders []Order, err error) {
	err = s.db.Where(map[string]any{"status": Paid, "customer_id": []uint{1, 2}, "placed_at": nil}).Find(&orders).Error
	return
}

func (s *Shapes) WhereStructFields() (orders []Order, err error) {
	err = s.db.Where(&Order{Status: Paid}, "Status", "Total").Find(&orders).Error
	return
}

func (s *Shapes) WhereNamed(text string) (customers []Customer, err error) {
	err = s.db.Where("name = @text OR email = @text", map[string]any{"text": text}).Find(&customers).Error
	return
}

func (s *Shapes) WhereNull() (orders []Order, err error) {
	err = s.db.Where("placed_at IS NULL").Where("remark = ?", nil).Find(&orders).Error
	return
}

func (s *Shapes) WhereColumnOnly() (orders []Order, err error) {
	err = s.db.Where("status", Paid).Where("customer_id", []uint{1, 2}).Find(&orders).Error
	return
}

func (s *Shapes) WhereNumber() (orders []Order, err error) {
	err = s.db.Where(1).Find(&orders).Error
	return
}

func (s *Shapes) WhereGroup() (orders []Order, err error) {
	err = s.db.Where(
		s.db.Where("status = ?", Paid).Or("status = ?", Placed),
	).Where("total > ?", 1).Find(&orders).Error
	return
}

func (s *Shapes) WhereSubquery() (orders []Order, err error) {
	ids := s.db.Model(&Customer{}).Select("id").Where("active = ?", true)
	err = s.db.Where("customer_id IN (?)", ids).Find(&orders).Error
	return
}

func (s *Shapes) WhereClause() (orders []Order, err error) {
	err = s.db.Where(clause.Eq{Column: "status", Value: Paid}).
		Where(clause.IN{Column: clause.Column{Name: "id"}, Values: []any{1, 2}}).Find(&orders).Error
	return
}

func (s *Shapes) WhereTuples() (lines []OrderLine, err error) {
	err = s.db.Where("(order_id, sku) IN ?", [][]any{{1, "a"}, {2, "b"}}).Find(&lines).Error
	return
}

// ---- columns

func (s *Shapes) SelectText() (rows []OrderRow, err error) {
	err = s.db.Model(&Order{}).Select("id, total").Scan(&rows).Error
	return
}

func (s *Shapes) SelectNames() (orders []Order, err error) {
	err = s.db.Select("ID", "status", "remark").Find(&orders).Error
	return
}

func (s *Shapes) SelectList() (orders []Order, err error) {
	err = s.db.Select([]string{"id", "status"}).Find(&orders).Error
	return
}

func (s *Shapes) SelectArguments() (rows []OrderRow, err error) {
	err = s.db.Model(&Order{}).Select("id, COALESCE(total, ?) AS total", 0).Scan(&rows).Error
	return
}

func (s *Shapes) Omit() (orders []Order, err error) {
	err = s.db.Omit("Note", "total").Find(&orders).Error
	return
}

func (s *Shapes) Distinct() (orders []Order, err error) {
	err = s.db.Distinct("status", "total").Order("status").Find(&orders).Error
	return
}

func (s *Shapes) Pluck() (emails []string, err error) {
	err = s.db.Model(&Customer{}).Where("active = ?", true).Pluck("email", &emails).Error
	return
}

func (s *Shapes) PluckDistinct() (statuses []string, err error) {
	err = s.db.Model(&Order{}).Distinct().Pluck("status", &statuses).Error
	return
}

func (s *Shapes) GroupBy() (counts []StatusCount, err error) {
	err = s.db.Model(&Order{}).Select("status, count(*) as count").
		Group("status").Having("count(*) > ?", 1).Order("count DESC").Scan(&counts).Error
	return
}

// ---- counts

func (s *Shapes) Count() (count int64, err error) {
	err = s.db.Model(&Order{}).Where("status = ?", Paid).Count(&count).Error
	return
}

func (s *Shapes) CountColumn() (count int64, err error) {
	err = s.db.Model(&Order{}).Select("customer_id").Count(&count).Error
	return
}

func (s *Shapes) CountDistinct() (count int64, err error) {
	err = s.db.Model(&Order{}).Distinct("customer_id").Count(&count).Error
	return
}

func (s *Shapes) CountGroups() (count int64, err error) {
	err = s.db.Model(&Order{}).Group("status").Count(&count).Error
	return
}

func (s *Shapes) CountThenFind() (orders []Order, count int64, err error) {
	query := s.db.Model(&Order{}).Where("status = ?", Paid).Order("id")
	if err = query.Count(&count).Error; err != nil {
		return
	}
	err = query.Limit(10).Find(&orders).Error
	return
}

func (s *Shapes) CountOfPreload() (count int64, err error) {
	err = s.db.Model(&Order{}).Preload("Lines").Order("id").Limit(3).Count(&count).Error
	return
}

func (s *Shapes) Exists() (bool, error) {
	var found bool
	err := s.db.Model(&Order{}).Select("count(*) > 0").Where("total > ?", 1).Find(&found).Error
	return found, err
}

// ---- joins

func (s *Shapes) JoinText() (orders []Order, err error) {
	err = s.db.Joins("LEFT JOIN customers c ON c.id = orders.customer_id AND c.active = ?", true).
		Where("c.email = ?", "a").Find(&orders).Error
	return
}

func (s *Shapes) JoinAssociation() (orders []Order, err error) {
	err = s.db.Joins("Customer").Find(&orders).Error
	return
}

func (s *Shapes) JoinAssociationCondition() (orders []Order, err error) {
	err = s.db.Joins("Customer", s.db.Where(&Customer{Active: true})).Where("Customer.name = ?", "a").Find(&orders).Error
	return
}

func (s *Shapes) JoinInner() (customers []Customer, err error) {
	err = s.db.InnerJoins("Profile").Find(&customers).Error
	return
}

func (s *Shapes) JoinSelect() (rows []OrderRow, err error) {
	err = s.db.Table("orders o").Select("o.id, o.total").
		Joins("JOIN customers c ON c.id = o.customer_id").
		Where("c.active = ?", true).Order("o.id desc").Scan(&rows).Error
	return
}

func (s *Shapes) JoinFirst() (order Order, err error) {
	err = s.db.Joins("JOIN customers ON customers.id = orders.customer_id").First(&order).Error
	return
}

// ---- associations

func (s *Shapes) Preload() (customers []Customer, err error) {
	err = s.db.Preload("Orders").Find(&customers).Error
	return
}

func (s *Shapes) PreloadNested() (customers []Customer, err error) {
	err = s.db.Preload("Orders.Lines").Preload("Profile").Find(&customers).Error
	return
}

func (s *Shapes) PreloadCondition() (customers []Customer, err error) {
	err = s.db.Preload("Orders", "status = ?", Paid).Find(&customers).Error
	return
}

func (s *Shapes) PreloadFunction() (customers []Customer, err error) {
	err = s.db.Preload("Orders", func(db *gorm.DB) *gorm.DB {
		return db.Order("orders.total DESC").Select("id", "customer_id")
	}).Find(&customers).Error
	return
}

func (s *Shapes) PreloadManyToMany() (order Order, err error) {
	err = s.db.Preload("Tags").Preload("Customer").First(&order).Error
	return
}

func (s *Shapes) PreloadAll() (orders []Order, err error) {
	err = s.db.Preload(clause.Associations).Find(&orders).Error
	return
}

func (s *Shapes) AssociationFind() (tags []Tag, err error) {
	err = s.db.Model(&Order{ID: 1}).Association("Tags").Find(&tags)
	return
}

func (s *Shapes) AssociationCount() int64 {
	return s.db.Model(&Order{ID: 1}).Where("quantity > ?", 1).Association("Lines").Count()
}

// ---- tables

func (s *Shapes) Table() (rows []OrderRow, err error) {
	err = s.db.Table("orders").Select("id", "total").Where("total > ?", 1).Find(&rows).Error
	return
}

func (s *Shapes) TableAlias() (orders []Order, err error) {
	err = s.db.Table("orders AS o").Where("o.total > ?", 1).Find(&orders).Error
	return
}

func (s *Shapes) TableSubquery() (count int64, err error) {
	part := s.db.Model(&Order{}).Select("customer_id").Group("customer_id")
	err = s.db.Table("(?) AS t", part).Count(&count).Error
	return
}

func (s *Shapes) Unscoped() (orders []Order, err error) {
	err = s.db.Unscoped().Where("deleted_at IS NOT NULL").Find(&orders).Error
	return
}

// ---- clauses

func (s *Shapes) ForUpdate() (order Order, err error) {
	err = s.db.Clauses(clause.Locking{Strength: "UPDATE"}).First(&order, 1).Error
	return
}

func (s *Shapes) ForUpdateSkipLocked() (orders []Order, err error) {
	err = s.db.Clauses(clause.Locking{Strength: "UPDATE", Options: "SKIP LOCKED"}).Limit(1).Find(&orders).Error
	return
}

func (s *Shapes) OrderByColumn() (orders []Order, err error) {
	err = s.db.Order(clause.OrderByColumn{Column: clause.Column{Name: "total"}, Desc: true}).Order("id").Find(&orders).Error
	return
}

func (s *Shapes) LimitOffset() (orders []Order, err error) {
	err = s.db.Limit(10).Offset(20).Find(&orders).Error
	return
}

func (s *Shapes) OffsetOnly() (orders []Order, err error) {
	err = s.db.Offset(20).Find(&orders).Error
	return
}

func (s *Shapes) LimitCancelled() (orders []Order, err error) {
	err = s.db.Limit(10).Offset(5).Limit(-1).Offset(-1).Find(&orders).Error
	return
}

// ---- the same db again

// ReuseLeaks sends the status of the first query with the second one as well.
func (s *Shapes) ReuseLeaks() (orders []Order, err error) {
	query := s.db.Where("total > ?", 1)
	query.Where("status = ?", Paid).Find(&orders)
	err = query.Where("status = ?", Shipped).Find(&orders).Error
	return
}

func (s *Shapes) ReuseSession() (orders []Order, err error) {
	query := s.db.Where("total > ?", 1).Session(&gorm.Session{})
	query.Where("status = ?", Paid).Find(&orders)
	err = query.Where("status = ?", Shipped).Find(&orders).Error
	return
}

func (s *Shapes) ReuseContext(ctx context.Context) (orders []Order, err error) {
	query := s.db.Where("total > ?", 1).WithContext(ctx)
	query.Where("status = ?", Paid).Find(&orders)
	err = query.Where("status = ?", Shipped).Find(&orders).Error
	return
}

// ReuseFilled asks for the key that the first query found.
func (s *Shapes) ReuseFilled() (order Order, err error) {
	s.db.First(&order)
	err = s.db.Where("status = ?", Paid).First(&order).Error
	return
}

func (s *Shapes) SessionNew() (orders []Order, err error) {
	query := s.db.Where("total > ?", 1)
	err = query.Session(&gorm.Session{NewDB: true}).Find(&orders).Error
	return
}

// ---- SQL

func (s *Shapes) Raw() (rows []OrderRow, err error) {
	err = s.db.Raw("SELECT id, total FROM orders WHERE status = ? AND id IN ?", Paid, []uint{1, 2}).Scan(&rows).Error
	return
}

func (s *Shapes) RawNamed() (rows []OrderRow, err error) {
	err = s.db.Raw("SELECT id, total FROM orders WHERE total > @low AND total < @high",
		map[string]any{"low": 1, "high": 9}).Scan(&rows).Error
	return
}

func (s *Shapes) Rows() error {
	rows, err := s.db.Model(&Order{}).Where("status = ?", Paid).Rows()
	if err != nil {
		return err
	}
	defer rows.Close()
	for rows.Next() {
		var order Order
		if err := s.db.ScanRows(rows, &order); err != nil {
			return err
		}
	}
	return rows.Err()
}

func (s *Shapes) Row() (total int64, err error) {
	err = s.db.Table("orders").Select("sum(total)").Row().Scan(&total)
	return
}

// ---- with type parameters

func (s *Shapes) GenericFind(ctx context.Context) ([]Order, error) {
	return gorm.G[Order](s.db).Where("status = ?", Paid).Order("id").Find(ctx)
}

func (s *Shapes) GenericFirst(ctx context.Context) (Order, error) {
	return gorm.G[Order](s.db).Where("id = ?", 1).First(ctx)
}

func (s *Shapes) GenericReuse(ctx context.Context) error {
	query := gorm.G[Order](s.db).Where("total > ?", 1)
	if _, err := query.Where("status = ?", Paid).Find(ctx); err != nil {
		return err
	}
	_, err := query.Where("status = ?", Shipped).Find(ctx)
	return err
}

func ByID[T any](db *gorm.DB, id uint) (*T, error) {
	var found T
	if err := db.Where("id = ?", id).First(&found).Error; err != nil {
		return nil, err
	}
	return &found, nil
}

func (s *Shapes) GenericHelper(id uint) (*Customer, error) {
	return ByID[Customer](s.db, id)
}
