package shop

import (
	"context"
	"errors"

	"gorm.io/gorm"
	"gorm.io/gorm/clause"
)

// Writes changes rows.
type Writes struct {
	db *gorm.DB
}

func NewWrites(db *gorm.DB) *Writes {
	return &Writes{db: db}
}

// ---- insert

func (w *Writes) Create(name string) (uint, error) {
	customer := Customer{Name: name, Email: "a"}
	if err := w.db.Create(&customer).Error; err != nil {
		return 0, err
	}
	return customer.ID, nil
}

func (w *Writes) CreateWithKey(id uint) error {
	return w.db.Create(&Order{ID: id, CustomerID: 1, Status: Placed}).Error
}

func (w *Writes) CreateMany() error {
	lines := []OrderLine{{OrderID: 1, SKU: "a"}, {OrderID: 1, SKU: "b"}}
	return w.db.Create(&lines).Error
}

func (w *Writes) CreateInBatches() error {
	lines := []*OrderLine{{SKU: "a"}, {SKU: "b"}, {SKU: "c"}}
	return w.db.CreateInBatches(lines, 2).Error
}

// CreateWithDefault sends 5 instead of a zero rating, and no token if there is none, since
// only the database can compute it.
func (w *Writes) CreateWithDefault(rating int, token string) error {
	return w.db.Create(&Review{OrderID: 1, Rating: rating, Token: token}).Error
}

func (w *Writes) CreateWithChildren() error {
	order := Order{
		Customer: Customer{Name: "a", Email: "a"},
		Lines:    []OrderLine{{SKU: "a"}, {SKU: "b"}},
		Tags:     []Tag{{Code: "a"}},
	}
	return w.db.Create(&order).Error
}

func (w *Writes) CreateWithoutChildren() error {
	order := Order{CustomerID: 1, Lines: []OrderLine{{SKU: "a"}}}
	return w.db.Omit(clause.Associations).Create(&order).Error
}

func (w *Writes) CreateSelected() error {
	return w.db.Select("Name", "Email").Create(&Customer{Name: "a", Email: "a", Active: true}).Error
}

func (w *Writes) CreateMap() error {
	return w.db.Model(&Tag{}).Create(map[string]any{"code": "a", "label": "b"}).Error
}

func (w *Writes) CreateOrIgnore() error {
	return w.db.Clauses(clause.OnConflict{DoNothing: true}).Create(&Tag{Code: "a"}).Error
}

func (w *Writes) CreateOrUpdateColumns() error {
	return w.db.Clauses(clause.OnConflict{
		Columns:   []clause.Column{{Name: "code"}},
		DoUpdates: clause.AssignmentColumns([]string{"label"}),
	}).Create(&Tag{Code: "a", Label: "b"}).Error
}

func (w *Writes) CreateOrUpdateAll() error {
	return w.db.Clauses(clause.OnConflict{UpdateAll: true}).Create(&Order{ID: 1, CustomerID: 1}).Error
}

func (w *Writes) CreateOrAdd() error {
	return w.db.Clauses(clause.OnConflict{
		Columns:   []clause.Column{{Name: "id"}},
		DoUpdates: clause.Assignments(map[string]any{"quantity": gorm.Expr("order_lines.quantity + ?", 1)}),
	}).Create(&OrderLine{ID: 1, Quantity: 1}).Error
}

func (w *Writes) FirstOrCreate(name string) (customer Customer, err error) {
	err = w.db.Where(Customer{Email: "a"}).Attrs(Customer{Name: name}).FirstOrCreate(&customer).Error
	return
}

func (w *Writes) FirstOrCreateAssign() (tag Tag, err error) {
	err = w.db.Where("code = ?", "a").Assign(Tag{Label: "b"}).FirstOrCreate(&tag).Error
	return
}

func (w *Writes) FirstOrInit() (tag Tag, err error) {
	err = w.db.Where(Tag{Code: "a"}).FirstOrInit(&tag).Error
	return
}

// ---- save

func (w *Writes) Save(id uint) error {
	return w.db.Save(&Order{ID: id, CustomerID: 1, Status: Paid}).Error
}

func (w *Writes) SaveLoaded(id uint) error {
	var order Order
	if err := w.db.First(&order, "id = ?", id).Error; err != nil {
		return err
	}
	order.Status = Paid
	return w.db.Save(&order).Error
}

func (w *Writes) SaveMany() error {
	tags := []Tag{{Code: "a"}, {Code: "b"}}
	return w.db.Save(&tags).Error
}

// ---- update

func (w *Writes) UpdateColumnOfOne(id uint) error {
	return w.db.Model(&Order{}).Where("id = ?", id).Update("status", Paid).Error
}

// UpdateByModel sends nothing if the key is zero, since that would change every row.
func (w *Writes) UpdateByModel(id uint) error {
	return w.db.Model(&Order{ID: id}).Update("Note", "a").Error
}

// UpdatesStruct leaves out what is zero.
func (w *Writes) UpdatesStruct(note string, total int64) error {
	return w.db.Model(&Order{}).Where("id = ?", 1).Updates(Order{Status: Paid, Note: note, Total: total}).Error
}

func (w *Writes) UpdatesSelected(note string) error {
	return w.db.Model(&Order{}).Where("id = ?", 1).Select("Note", "Total").Updates(Order{Note: note}).Error
}

func (w *Writes) UpdatesOwn(name string) error {
	customer := Customer{Name: name, Active: true}
	customer.ID = 1
	return w.db.Updates(&customer).Error
}

func (w *Writes) UpdatesMap() error {
	return w.db.Model(&Order{}).Where("id = ?", 1).Updates(map[string]any{"total": 0, "status": Paid, "Note": ""}).Error
}

func (w *Writes) UpdatesMapIf(name string, active *bool) error {
	changes := map[string]any{"phone": nil}
	if name != "" {
		changes["name"] = name
	}
	if active != nil {
		changes["active"] = *active
	}
	return w.db.Model(&Customer{}).Where("id = ?", 1).Updates(changes).Error
}

func (w *Writes) UpdateExpr() error {
	return w.db.Model(&OrderLine{}).Where("id = ?", 1).
		Update("quantity", gorm.Expr("quantity - ?", 1)).Error
}

// UpdateColumn does not touch the time of the last change.
func (w *Writes) UpdateColumn() error {
	return w.db.Model(&Order{}).Where("id = ?", 1).UpdateColumn("total", gorm.Expr("total + ?", 1)).Error
}

func (w *Writes) UpdateTable() error {
	return w.db.Table("orders").Where("id = ?", 1).Updates(map[string]any{"total": 1}).Error
}

func (w *Writes) UpdateSubquery() error {
	return w.db.Model(&Order{}).Where("id = ?", 1).
		Update("total", w.db.Model(&OrderLine{}).Select("SUM(quantity * unit_price)").Where("order_id = orders.id")).Error
}

func (w *Writes) UpdateReturning() (orders []Order, err error) {
	err = w.db.Model(&orders).Clauses(clause.Returning{}).Where("status = ?", Placed).Update("status", Paid).Error
	return
}

func (w *Writes) UpdateAll() error {
	return w.db.Session(&gorm.Session{AllowGlobalUpdate: true}).Model(&Order{}).Update("total", 0).Error
}

// ---- delete

// Delete marks the row, since an order has a gorm.DeletedAt.
func (w *Writes) Delete(id uint) error {
	return w.db.Delete(&Order{}, id).Error
}

func (w *Writes) DeleteWhere() error {
	return w.db.Where("status = ?", Cancelled).Delete(&Order{}).Error
}

func (w *Writes) DeleteLoaded() error {
	order := Order{ID: 1}
	return w.db.Delete(&order).Error
}

func (w *Writes) DeleteForever() error {
	return w.db.Unscoped().Delete(&Order{}, "id = ?", 1).Error
}

func (w *Writes) DeleteRow() error {
	return w.db.Where("order_id = ? AND sku = ?", 1, "a").Delete(&OrderLine{}).Error
}

func (w *Writes) DeleteMany(ids []uint) error {
	return w.db.Delete(&[]OrderLine{}, ids).Error
}

func (w *Writes) DeleteIf(status OrderStatus) error {
	query := w.db.Where("total = ?", 0)
	if status != "" {
		query = query.Where("status = ?", status)
	}
	return query.Delete(&Order{}).Error
}

// ---- associations

func (w *Writes) AssociationAppend() error {
	return w.db.Model(&Order{ID: 1}).Association("Tags").Append(&Tag{Code: "a"})
}

func (w *Writes) AssociationReplace() error {
	return w.db.Model(&Order{ID: 1}).Association("Tags").Replace([]Tag{{Code: "a"}, {Code: "b"}})
}

func (w *Writes) AssociationDelete() error {
	return w.db.Model(&Order{ID: 1}).Association("Lines").Delete(&OrderLine{ID: 2})
}

func (w *Writes) AssociationClear() error {
	return w.db.Model(&Order{ID: 1}).Association("Tags").Clear()
}

// ---- transactions and SQL

func (w *Writes) Transaction() error {
	return w.db.Transaction(func(tx *gorm.DB) error {
		var order Order
		if err := tx.Clauses(clause.Locking{Strength: "UPDATE"}).Where("id = ?", 1).First(&order).Error; err != nil {
			return err
		}
		if err := tx.Model(&order).Update("status", Paid).Error; err != nil {
			return err
		}
		return tx.Create(&Review{OrderID: order.ID, Rating: 1}).Error
	})
}

func (w *Writes) TransactionInside() error {
	return w.db.Transaction(func(tx *gorm.DB) error {
		return tx.Transaction(func(inner *gorm.DB) error {
			return inner.Delete(&OrderLine{}, 1).Error
		})
	})
}

func (w *Writes) BeginCommit() (err error) {
	tx := w.db.Begin()
	defer func() {
		if err != nil {
			tx.Rollback()
		}
	}()
	if err = tx.Exec("DELETE FROM order_lines WHERE order_id = ?", 1).Error; err != nil {
		return err
	}
	return tx.Commit().Error
}

func (w *Writes) Exec(ids []uint) error {
	result := w.db.Exec("UPDATE orders SET status = ? WHERE id IN ?", Paid, ids)
	if result.Error != nil {
		return result.Error
	}
	if result.RowsAffected == 0 {
		return errors.New("no order")
	}
	return nil
}

func (w *Writes) GenericUpdate(ctx context.Context) error {
	_, err := gorm.G[Order](w.db).Where("id = ?", 1).Update(ctx, "status", Paid)
	return err
}

func (w *Writes) GenericCreate(ctx context.Context) error {
	return gorm.G[Tag](w.db).Create(ctx, &Tag{Code: "a"})
}
