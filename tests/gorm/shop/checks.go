package shop

import (
	"context"
	"database/sql/driver"
	"errors"
	"fmt"
	"slices"
	"strings"
	"time"

	"gorm.io/gorm"
	"gorm.io/gorm/clause"
)

// Checks has what somebody else tried to find mistakes with.
type Checks struct {
	db *gorm.DB
}

func NewChecks(db *gorm.DB) *Checks {
	return &Checks{db: db}
}

type Region struct {
	ID    uint
	Label string
}

type Market struct {
	ID       uint
	Title    string
	RegionID uint
	Region   Region
}

type License struct {
	ID       uint
	VendorID uint
	Serial   string
}

type Label struct {
	ID   uint
	Word string
}

type Vendor struct {
	gorm.Model
	Name     string
	Level    int
	Active   bool
	MarketID *uint
	Market   *Market
	License  License
	Goods    []Good
	Labels   []Label `gorm:"many2many:vendor_tags"`
}

type Good struct {
	ID       uint
	VendorID uint
	Kind     string
	Age      int
}

type Memo struct {
	ID        uint
	Text      string
	CreatedAt time.Time
	UpdatedAt time.Time
	DeletedAt gorm.DeletedAt
}

type Entry struct {
	ID   uint
	Text string
}

func (p *Checks) OneBranch(name string) error {
	q := p.db.Model(&Memo{})
	if name != "" {
		q = q.Where("text = ?", name)
	}
	var out []Memo
	return q.Find(&out).Error
}

func (p *Checks) NoAssignShared(name string) error {
	q := p.db.Where("id > ?", 1)
	if name != "" {
		q.Where("text = ?", name)
	}
	var out []Memo
	return q.Find(&out).Error
}

func (p *Checks) NoAssignFresh(name string) error {
	q := p.db.WithContext(context.Background())
	if name != "" {
		q.Where("text = ?", name)
	}
	var out []Memo
	return q.Find(&out).Error
}

func (p *Checks) Session() {
	base := p.db.Where("id > ?", 1).Session(&gorm.Session{})
	var a, b []Memo
	base.Where("text = ?", "a").Find(&a)
	base.Where("text = ?", "b").Order("id").Find(&b)
}

func (p *Checks) Leak() {
	base := p.db.Where("id > ?", 1)
	var a, b []Memo
	base.Where("text = ?", "a").Order("id").Find(&a)
	base.Where("text = ?", "b").Limit(3).Find(&b)
}

func (p *Checks) ZeroStruct(name string, level int) error {
	var out []Vendor
	return p.db.Where(&Vendor{Name: name, Level: level, Active: false}).Find(&out).Error
}

func (p *Checks) UpdatesStruct(id uint, text string, on bool) error {
	return p.db.Model(&Vendor{}).Where("id = ?", id).Updates(Vendor{Name: text, Active: on}).Error
}

func (p *Checks) UpdatesSelect(id uint, text string) error {
	return p.db.Model(&Vendor{}).Where("id = ?", id).Select("name", "Active").Updates(Vendor{Name: text}).Error
}

func (p *Checks) LoadSave(id uint, text string) error {
	var n Memo
	if err := p.db.First(&n, id).Error; err != nil {
		return err
	}
	n.Text = text
	return p.db.Save(&n).Error
}

func (p *Checks) PreloadSave(id uint) error {
	var o Vendor
	if err := p.db.Preload("Goods").First(&o, id).Error; err != nil {
		return err
	}
	o.Level++
	return p.db.Save(&o).Error
}

func (p *Checks) Deletes(id uint, ids []uint) {
	p.db.Delete(&Memo{}, id)
	p.db.Unscoped().Delete(&Memo{}, "text = ?", "a")
	p.db.Where("id IN ?", ids).Delete(&Memo{})
	p.db.Delete(&Good{}, ids)
}

func (p *Checks) Tx(stop bool) error {
	return p.db.Transaction(func(tx *gorm.DB) error {
		if err := tx.Create(&Entry{Text: "a"}).Error; err != nil {
			return err
		}
		if stop {
			return errors.New("stop")
		}
		return tx.Model(&Memo{}).Where("id = ?", 1).Update("text", "b").Error
	})
}

func (p *Checks) BeginDefer(fail bool) (err error) {
	tx := p.db.Begin()
	defer func() {
		if err != nil {
			tx.Rollback()
			p.db.Create(&Entry{Text: "failed"})
			return
		}
		err = tx.Commit().Error
	}()
	if fail {
		err = errors.New("x")
		return
	}
	err = tx.Delete(&Good{}, 3).Error
	return
}

func older(age int) func(*gorm.DB) *gorm.DB {
	return func(db *gorm.DB) *gorm.DB {
		if age <= 0 {
			return db
		}
		return db.Where("age > ?", age)
	}
}

func page(n, size int) func(*gorm.DB) *gorm.DB {
	return func(db *gorm.DB) *gorm.DB {
		if n <= 0 {
			n = 1
		}
		switch {
		case size > 100:
			size = 100
		case size <= 0:
			size = 10
		}
		return db.Offset((n - 1) * size).Limit(size)
	}
}

func (p *Checks) Scopes(age int, n int, size int) error {
	var out []Good
	return p.db.Scopes(older(age), page(n, size)).Find(&out).Error
}

func (p *Checks) CountFind(kind string) ([]Good, int64, error) {
	var total int64
	var out []Good
	q := p.db.Model(&Good{})
	if kind != "" {
		q = q.Where("kind = ?", kind)
	}
	if err := q.Count(&total).Error; err != nil {
		return nil, 0, err
	}
	if total == 0 {
		return out, 0, nil
	}
	err := q.Order("age desc").Offset(5).Limit(10).Find(&out).Error
	return out, total, err
}

func (p *Checks) Loop() {
	var goods []Good
	p.db.Find(&goods)
	for _, one := range goods {
		if one.Age == 0 {
			p.db.Create(&Entry{Text: "zero"})
			continue
		}
		if one.Kind == "end" {
			p.db.Exec("UPDATE ends SET n = n + 1")
			break
		}
		p.db.Model(&one).Update("age", one.Age+1)
	}
	p.db.Exec("SELECT 'done'")
}

func (p *Checks) Named(id uint) (n Memo, err error) {
	if err = p.db.First(&n, id).Error; err != nil {
		return
	}
	err = p.db.Model(&n).Update("text", "seen").Error
	return
}

func (p *Checks) FirstOrCreate(text string) error {
	var n Memo
	return p.db.Where(Memo{Text: text}).Attrs(Memo{ID: 5}).FirstOrCreate(&n).Error
}

func (p *Checks) FirstOrCreateAssign(kind string) error {
	var good Good
	return p.db.Where("vendor_id = ?", 1).Assign(Good{Kind: kind}).FirstOrCreate(&good).Error
}

func (p *Checks) CreateNested(title string) error {
	o := Vendor{Name: "a", Market: &Market{Title: title, Region: Region{Label: "x"}}, Goods: []Good{{Kind: "cat"}, {Kind: "dog"}}, License: License{Serial: "s"}, Labels: []Label{{Word: "w"}}}
	return p.db.Create(&o).Error
}

func (p *Checks) CreateOmit() error {
	o := Vendor{Name: "a", Goods: []Good{{Kind: "cat"}}, License: License{Serial: "s"}}
	if err := p.db.Omit("Goods").Create(&o).Error; err != nil {
		return err
	}
	o2 := Vendor{Name: "b", Goods: []Good{{Kind: "cat"}}, License: License{Serial: "s"}}
	return p.db.Omit(clause.Associations).Create(&o2).Error
}

func (p *Checks) Upsert(text string) error {
	var n Memo
	err := p.db.Where("text = ?", text).First(&n).Error
	if errors.Is(err, gorm.ErrRecordNotFound) {
		return p.db.Create(&Memo{Text: text}).Error
	} else if err != nil {
		return err
	}
	return p.db.Model(&n).Updates(map[string]any{"text": text, "deleted_at": nil}).Error
}

func (p *Checks) SameVariable(ids []uint) {
	var good Good
	for _, id := range ids {
		p.db.First(&good, id)
	}
}

func (p *Checks) SameVariableTwice() {
	var good Good
	p.db.First(&good, 1)
	p.db.First(&good, 2)
}

func load(db *gorm.DB, into any, text string) error {
	return db.Where("text = ?", text).Find(into).Error
}

func (p *Checks) FilledByHelper() {
	list := []Memo{}
	load(p.db, &list, "a")
	for _, n := range list {
		p.db.Model(&Entry{}).Where("id = ?", n.ID).Update("text", n.Text)
	}
}

func timed(run func()) { run() }

func loadTimed(db *gorm.DB, into any) (err error) {
	timed(func() { err = db.Find(into).Error })
	if err != nil {
		return err
	}
	return nil
}

func (p *Checks) FindInList() {
	list := []Memo{}
	loadTimed(p.db, &list)
	var s Memo
	for i := range []int{1, 2} {
		s = Memo{}
		for c := range list {
			if list[c].Text == fmt.Sprint(i) {
				s = list[c]
			}
		}
		if s.ID == 0 {
			p.db.Create(&Memo{Text: "n"})
		} else if s.Text != "" {
			s.Text = "changed"
			p.db.Save(s)
		}
	}
}

func (p *Checks) OrGroup(a string, b int) {
	var out []Vendor
	q := p.db.Where("active = ?", true)
	or := p.db.Where("name = ?", a)
	if b > 0 {
		or = or.Or("level = ?", b)
	}
	q.Where(or).Find(&out)
}

func (p *Checks) OrFlat(a string) {
	var out []Vendor
	q := p.db.Where("active = ?", true)
	if a != "" {
		q = q.Or("name = ?", a)
	}
	q.Find(&out)
}

func (p *Checks) Map(name string, market *uint) {
	m := map[string]any{"name": name}
	if market != nil {
		m["market_id"] = *market
	}
	var out []Vendor
	p.db.Where(m).Find(&out)
	p.db.Where(map[string]any{"market_id": nil}).Find(&out)
	p.db.Where(map[string]any{"level": []int{1, 2}}).Find(&out)
}

func (p *Checks) Short(id uint) {
	var out []Memo
	p.db.Where("text", "a").Find(&out)
	p.db.Where(id).Find(&out)
	p.db.Find(&out, []uint{1, 2})
	p.db.Where("id", []uint{1, 2}).Find(&out)
}

func (p *Checks) ModelKey(id uint) error {
	n := Memo{ID: id}
	return p.db.Model(&n).Update("text", "z").Error
}

func (p *Checks) Batches() error {
	var out []Memo
	return p.db.Where("id > ?", 0).FindInBatches(&out, 10, func(tx *gorm.DB, n int) error {
		for _, one := range out {
			tx.Create(&Entry{Text: one.Text})
		}
		return nil
	}).Error
}

func (p *Checks) Counts() {
	var n int64
	p.db.Model(&Vendor{}).Distinct("name").Count(&n)
	p.db.Model(&Vendor{}).Select("name").Count(&n)
	p.db.Model(&Vendor{}).Group("name").Count(&n)
	p.db.Table("vendors").Where("level = 1").Count(&n)
	p.db.Model(&Vendor{}).Select("name, level").Count(&n)
}

func (p *Checks) Builder(kind string, age int) {
	var sb strings.Builder
	sb.WriteString("SELECT * FROM goods WHERE 1=1")
	args := []any{}
	if kind != "" {
		sb.WriteString(" AND kind = ?")
		args = append(args, kind)
	}
	if age > 0 {
		sb.WriteString(" AND age = ?")
		args = append(args, age)
	}
	var out []Good
	p.db.Raw(sb.String(), args...).Scan(&out)
}

func (p *Checks) Conds(kind string, age int) {
	conds := []string{}
	args := []any{}
	if kind != "" {
		conds = append(conds, "kind = ?")
		args = append(args, kind)
	}
	if age > 0 {
		conds = append(conds, "age = ?")
		args = append(args, age)
	}
	var out []Good
	p.db.Where(strings.Join(conds, " AND "), args...).Find(&out)
}

type Watched struct {
	ID   uint
	Text string
	Hits int
}

func (h *Watched) BeforeUpdate(tx *gorm.DB) error {
	tx.Statement.SetColumn("Hits", 9)
	return nil
}

func (h *Watched) AfterCreate(tx *gorm.DB) error {
	return tx.Create(&Entry{Text: "made"}).Error
}

func (h *Watched) BeforeDelete(tx *gorm.DB) error {
	return tx.Where("text = ?", h.Text).Delete(&Entry{}).Error
}

func (h *Watched) AfterFind(tx *gorm.DB) error {
	return tx.Exec("UPDATE seen SET n = n + 1").Error
}

func (p *Checks) Hooks() {
	p.db.Create(&Watched{Text: "a"})
	p.db.Model(&Watched{}).Where("id = ?", 1).Update("text", "b")
	p.db.Delete(&Watched{}, 1)
}

func (p *Checks) AfterFind() {
	var h Watched
	p.db.First(&h, 1)
}

type hidden struct {
	ID    uint
	Color string
}

type Envelope struct {
	hidden
	Size int
}

func (p *Checks) Unexported() {
	p.db.Create(&Envelope{Size: 1})
	p.db.Find(&[]Envelope{})
}

type Setting struct {
	ID     uint
	Once   string   `gorm:"<-:create"`
	Never  string   `gorm:"->"`
	Skip   string   `gorm:"-"`
	Data   []string `gorm:"serializer:json"`
	Stamp  int64    `gorm:"autoUpdateTime:milli"`
	Amount int      `gorm:"default:7"`
	Kind   string   `gorm:"default:uuid()"`
}

func (p *Checks) Setting(amount int) {
	r := Setting{Once: "a", Amount: amount}
	p.db.Create(&r)
	p.db.Save(&Setting{ID: 3, Once: "b"})
	p.db.Model(&Setting{ID: 3}).Updates(map[string]any{"once": "c", "amount": 0})
}

type Repo[T any] struct{ db *gorm.DB }

func (r Repo[T]) Get(id uint) (*T, error) {
	var t T
	if err := r.db.First(&t, id).Error; err != nil {
		return nil, err
	}
	return &t, nil
}

func (r Repo[T]) Drop(t *T) error { return r.db.Delete(t).Error }

func (p *Checks) Generic(id uint) error {
	r := Repo[Memo]{db: p.db}
	n, err := r.Get(id)
	if err != nil {
		return err
	}
	return r.Drop(n)
}

func (p *Checks) Restore(id uint) {
	p.db.Unscoped().Model(&Memo{}).Where("id = ?", id).Update("deleted_at", nil)
	p.db.Model(&Memo{}).Where("id = ?", id).UpdateColumn("text", gorm.Expr("CONCAT(text, ?)", "x"))
}

func (p *Checks) Lock(id uint) error {
	return p.db.Transaction(func(tx *gorm.DB) error {
		var n Memo
		if err := tx.Clauses(clause.Locking{Strength: "UPDATE"}).First(&n, id).Error; err != nil {
			return err
		}
		if n.Text == "" {
			return nil
		}
		return tx.Delete(&n).Error
	})
}

func (p *Checks) Labelled() {
	var vendors []Vendor
	p.db.Preload("Goods").Find(&vendors)
outer:
	for _, o := range vendors {
		for _, good := range o.Goods {
			if good.Age > 0 {
				p.db.Exec("UPDATE a SET n = 1")
				continue outer
			}
			if good.Kind == "" {
				break outer
			}
			p.db.Exec("UPDATE b SET n = 1")
		}
		p.db.Exec("UPDATE c SET n = 1")
	}
	p.db.Exec("UPDATE d SET n = 1")
}

func (p *Checks) Rows() error {
	rows, err := p.db.Model(&Good{}).Where("age > 1").Rows()
	if err != nil {
		return err
	}
	defer rows.Close()
	for rows.Next() {
		var good Good
		if err := p.db.ScanRows(rows, &good); err != nil {
			continue
		}
		p.db.Exec("UPDATE each SET n = 1")
	}
	return rows.Err()
}

func (p *Checks) Switch(by string, desc bool) {
	order := "id"
	switch by {
	case "age":
		order = "age"
		fallthrough
	case "kind":
		order += ", kind"
	default:
	}
	if desc {
		order += " DESC"
	}
	var out []Good
	p.db.Order(order).Find(&out)
}

func (p *Checks) ErrorLater(id uint) error {
	res := p.db.Model(&Good{}).Where("id = ?", id).Update("age", 0)
	if res.Error != nil {
		return res.Error
	}
	if res.RowsAffected == 0 {
		return p.db.Create(&Good{ID: id}).Error
	}
	return nil
}

func (p *Checks) check(n Memo) error {
	if n.Text == "bad" {
		return errors.New("bad")
	}
	return nil
}

func (p *Checks) Validate(text string) error {
	n := Memo{Text: text}
	if err := p.check(n); err != nil {
		p.db.Create(&Entry{Text: err.Error()})
		return err
	}
	return p.db.Create(&n).Error
}

func (p *Checks) Joins(name string) {
	var out []Vendor
	q := p.db.Joins("Market")
	if name != "" {
		q = q.Joins("JOIN goods ON goods.vendor_id = vendors.id AND goods.kind = ?", name).Group("vendors.id")
	}
	q.Preload("Labels").Where("Market.title = ?", "a").Find(&out)
	var n int64
	p.db.Model(&Vendor{}).Joins("Market").Count(&n)
}

type Base struct {
	ID uint `gorm:"primaryKey"`
}

type Crate struct {
	Base
	Code   string
	Amount int
}

func (p *Checks) CreateThen(code string) error {
	it := Crate{Code: code}
	if err := p.db.Create(&it).Error; err != nil {
		return err
	}
	if err := p.db.Model(&it).Update("amount", 2).Error; err != nil {
		return err
	}
	return p.db.Delete(&it).Error
}

func (p *Checks) CreateThenSave() error {
	it := Crate{Code: "a"}
	if err := p.db.Create(&it).Error; err != nil {
		return err
	}
	it.Amount = 5
	return p.db.Save(&it).Error
}

func (p *Checks) CreateThenPlainKey() error {
	n := Memo{Text: "a"}
	if err := p.db.Create(&n).Error; err != nil {
		return err
	}
	return p.db.Model(&n).Update("text", "b").Error
}

func (p *Checks) CreateThenModelKey() error {
	o := Vendor{Name: "a"}
	if err := p.db.Create(&o).Error; err != nil {
		return err
	}
	return p.db.Model(&o).Update("level", 3).Error
}

func (p *Checks) big(into any, text string, n int, order string) error {
	q := p.db.Model(into)
	if text != "" {
		q = q.Where("text = ?", text)
	}
	if n > 0 {
		q = q.Limit(n)
	}
	if order != "" {
		q = q.Order(fmt.Sprintf("%s %s", order, "desc"))
	}
	if err := q.Find(into).Error; err != nil {
		return fmt.Errorf("find %T: %w", into, err)
	}
	return nil
}

func (p *Checks) BigHelper() {
	list := []Memo{}
	if err := p.big(&list, "a", 3, "id"); err != nil {
		return
	}
	for _, n := range list {
		p.db.Exec("UPDATE each SET n = ?", n.ID)
	}
	if len(list) == 0 {
		p.db.Exec("UPDATE none SET n = 1")
	}
}

func (p *Checks) BigHelperVar() {
	var list []Memo
	if err := p.big(&list, "a", 3, "id"); err != nil {
		return
	}
	for _, n := range list {
		p.db.Exec("UPDATE each SET n = ?", n.ID)
	}
	if len(list) == 0 {
		p.db.Exec("UPDATE none SET n = 1")
	}
}

func (p *Checks) BigHelperMake() {
	list := make([]*Memo, 0)
	if err := p.big(&list, "a", 3, "id"); err != nil {
		return
	}
	for _, n := range list {
		p.db.Exec("UPDATE each SET n = ?", n.ID)
	}
}

func (p *Checks) BigHelperOne() {
	var n Memo
	if err := p.big(&n, "a", 3, "id"); err != nil {
		return
	}
	if n.ID == 0 {
		p.db.Exec("UPDATE none SET n = 1")
		return
	}
	p.db.Model(&n).Update("text", "found")
}

func (p *Checks) PreloadSaveOne(id uint) error {
	var o Vendor
	if err := p.db.Preload("Market").Preload("License").First(&o, id).Error; err != nil {
		return err
	}
	return p.db.Save(&o).Error
}

func (p *Checks) PreloadUpdates(id uint) error {
	var o Vendor
	if err := p.db.Preload("Goods").First(&o, id).Error; err != nil {
		return err
	}
	return p.db.Model(&o).Updates(Vendor{Level: 3}).Error
}

func (p *Checks) SetThenSave(id uint) error {
	var o Vendor
	if err := p.db.First(&o, id).Error; err != nil {
		return err
	}
	o.Goods = append(o.Goods, Good{Kind: "new"})
	return p.db.Save(&o).Error
}

func each(names []string, do func(string)) {
	for _, n := range names {
		do(n)
	}
}

func (p *Checks) Collected(names []string) {
	var picked []string
	each(names, func(n string) { picked = append(picked, n) })
	if len(picked) == 0 {
		p.db.Exec("UPDATE none SET n = 1")
		return
	}
	p.db.Exec("UPDATE some SET n = 1")
}

func (p *Checks) Collected2(names []string) {
	var picked []string
	strings.FieldsFunc("a b", func(r rune) bool {
		if len(names) > 0 {
			picked = append(picked, string(r))
		}
		return false
	})
	if len(picked) == 0 {
		p.db.Exec("UPDATE none SET n = 1")
	} else {
		p.db.Exec("UPDATE some SET n = 1")
	}
}

func (p *Checks) Init(text string) error {
	var n Memo
	if err := p.db.Where(Memo{Text: text}).FirstOrInit(&n).Error; err != nil {
		return err
	}
	return p.db.Save(&n).Error
}

func (p *Checks) CountOrder() {
	var n int64
	q := p.db.Model(&Memo{}).Order("id").Preload("X")
	q.Count(&n)
	var l []Memo
	p.db.Model(&Memo{}).Order("id").Limit(3).Count(&n)
	p.db.Model(&Memo{}).Order("text").Find(&l)
}

func (p *Checks) SaveList() {
	l := []Memo{{ID: 1, Text: "a"}, {ID: 2, Text: "b"}}
	p.db.Save(&l)
	var none []Memo
	p.db.Create(&none)
}

func (p *Checks) CreateList(names []string) {
	var l []Memo
	for _, n := range names {
		l = append(l, Memo{Text: n})
	}
	p.db.Create(&l)
}

func (p *Checks) Nested() error {
	return p.db.Transaction(func(tx *gorm.DB) error {
		tx.Exec("UPDATE one SET n = 1")
		if err := tx.Transaction(func(in *gorm.DB) error { return in.Exec("UPDATE two SET n = 1").Error }); err != nil {
			return err
		}
		return p.db.Exec("UPDATE outside SET n = 1").Error
	})
}

func (p *Checks) Sessions() {
	q := p.db.Where("id > 1")
	q.Session(&gorm.Session{NewDB: true}).Find(&[]Memo{})
	q.Session(&gorm.Session{SkipHooks: true}).Find(&[]Memo{})
	p.db.Session(&gorm.Session{AllowGlobalUpdate: true}).Model(&Memo{}).Update("text", "x")
	p.db.Session(&gorm.Session{DryRun: true}).Find(&[]Good{})
	p.db.Session(&gorm.Session{SkipHooks: true}).Create(&Watched{Text: "a"})
}

func (p *Checks) Global() {
	p.db.Delete(&Memo{})
	p.db.Model(&Memo{}).Update("text", "x")
	p.db.Where("1 = 1").Delete(&Memo{})
}

func (p *Checks) Inline(id uint) {
	p.db.First(&Memo{}, "id = ?", id)
	p.db.Last(&Memo{}, "text = ? OR text = ?", "a", "b")
	p.db.First(&Memo{}, "10")
	p.db.Take(&Memo{}, Memo{Text: "z"})
}

func (p *Checks) Recover(bad bool) {
	defer func() {
		if r := recover(); r != nil {
			p.db.Create(&Entry{Text: fmt.Sprint(r)})
		}
	}()
	if bad {
		panic("bad")
	}
	p.db.Exec("UPDATE fine SET n = 1")
}

func (p *Checks) Ignored() {
	var n Memo
	if err := p.db.First(&n).Error; err != nil {
		_ = err
	}
	n.Text = "z"
	p.db.Save(&n)
}

func (p *Checks) FindNotFound(text string) error {
	var n Memo
	err := p.db.Where("text = ?", text).Find(&n).Error
	if errors.Is(err, gorm.ErrRecordNotFound) {
		return p.db.Create(&Entry{Text: "never"}).Error
	}
	if n.ID == 0 {
		return p.db.Create(&Memo{Text: text}).Error
	}
	return nil
}

func (p *Checks) ModelReuse() {
	q := p.db.Model(&Memo{})
	var n int64
	var l []Memo
	q.Where("text = ?", "a").Count(&n)
	q.Where("id > ?", 2).Find(&l)
}

type SmallVendor struct {
	ID   uint
	Name string
}

func (p *Checks) Small() {
	var l []SmallVendor
	p.db.Model(&Vendor{}).Where("level = 1").Find(&l)
	p.db.Model(&Vendor{}).Select("name").Scan(&l)
	var names []string
	p.db.Model(&Vendor{}).Distinct().Order("name").Pluck("name", &names)
	p.db.Omit("Name", "level").Find(&[]Vendor{})
}

func (p *Checks) Allowed(by string) {
	allowed := map[string]string{"age": "age", "kind": "kind DESC"}
	order, ok := allowed[by]
	if !ok {
		order = "id"
	}
	p.db.Order(order).Find(&[]Good{})
}

func (p *Checks) Loops() {
	q := p.db.Model(&Good{})
	for i := 0; i < 2; i++ {
		q = q.Where("id <> ?", i)
	}
	q.Find(&[]Good{})
	for try := 0; try < 3; try++ {
		if err := p.db.Exec("UPDATE tried SET n = 1").Error; err == nil {
			return
		}
	}
	p.db.Exec("UPDATE gaveup SET n = 1")
}

type mover interface{ move(db *gorm.DB) }

type left struct{}

type right struct{}

func (left) move(db *gorm.DB) { db.Exec("UPDATE moved SET n = 1") }

func (right) move(db *gorm.DB) { db.Exec("UPDATE moved SET n = 2") }

func (p *Checks) Interface(r bool) {
	var m mover = left{}
	if r {
		m = right{}
	}
	m.move(p.db)
}

func (p *Checks) Channel(names []string) {
	ch := make(chan string, 9)
	go func() {
		defer close(ch)
		for _, n := range names {
			ch <- n
		}
	}()
	for n := range ch {
		p.db.Exec("UPDATE ch SET n = ?", n)
	}
}

func (p *Checks) alive() *gorm.DB { return p.db.Model(&Good{}).Where("age < ?", 20) }

func (p *Checks) Scoped(kind string) {
	var n int64
	p.alive().Count(&n)
	q := p.alive()
	if kind != "" {
		q = q.Where("kind = ?", kind)
	}
	q.Find(&[]Good{})
}

func (p *Checks) PointerZero(level int) {
	zero := uint(0)
	p.db.Model(&Vendor{}).Where("id = 1").Updates(&Vendor{MarketID: &zero, Level: level})
	p.db.Where(&Vendor{}).Find(&[]Vendor{})
	p.db.Where(&Vendor{Level: level}, "Level", "Active").Find(&[]Vendor{})
}

func (p *Checks) UpdatesNoModel(id uint) {
	p.db.Updates(&Memo{ID: id, Text: "x"})
	p.db.Model(&Memo{}).Updates(Memo{ID: 5, Text: "x"})
}

func (p *Checks) Param(n *Memo) error { return p.db.First(n).Error }

func (p *Checks) TxHelper(ctx context.Context, id uint) error {
	return p.inTx(ctx, func(tx *gorm.DB) error {
		if id == 0 {
			return errors.New("no id")
		}
		return tx.Exec("UPDATE in_tx SET n = 1").Error
	})
}

func (p *Checks) inTx(ctx context.Context, run func(*gorm.DB) error) error {
	tx := p.db.WithContext(ctx).Begin()
	if tx.Error != nil {
		return tx.Error
	}
	if err := run(tx); err != nil {
		tx.Rollback()
		return err
	}
	return tx.Commit().Error
}

func (p *Checks) ConflictList() {
	p.db.Clauses(clause.OnConflict{Columns: []clause.Column{{Name: "id"}}, DoUpdates: clause.Assignments(map[string]any{"text": "x"})}).Create(&[]Memo{{Text: "a"}})
	p.db.Clauses(clause.OnConflict{UpdateAll: true}).Create(&Memo{Text: "a"})
	p.db.CreateInBatches([]Memo{{Text: "a"}, {Text: "b"}}, 1)
}

func (p *Checks) Like(q string) {
	like := "%" + q + "%"
	tx := p.db.Model(&Memo{})
	if strings.TrimSpace(q) != "" {
		tx = tx.Where("text LIKE ? OR id = ?", like, q)
	}
	tx = tx.Where("id > ?", 3)
	tx.Order("id desc").Limit(-1).Offset(0).Find(&[]Memo{})
}

func (p *Checks) Generics() {
	ctx := context.Background()
	gorm.G[Memo](p.db).Where("text = ?", "a").First(ctx)
	gorm.G[Memo](p.db).Where("id = ?", 1).Update(ctx, "text", "b")
	gorm.G[Memo](p.db).Where("id = ?", 1).Delete(ctx)
	gorm.G[Memo](p.db).Create(ctx, &Memo{Text: "n"})
}

func (p *Checks) pull(q *gorm.DB, into any) error { return q.Find(into).Error }

// the same, but another function reads
func (p *Checks) further(into any, text string, n int, order string) error {
	q := p.db.Model(into)
	if text != "" {
		q = q.Where("text = ?", text)
	}
	if n > 0 {
		q = q.Limit(n)
	}
	if order != "" {
		q = q.Order(fmt.Sprintf("%s %s", order, "desc"))
	}
	if err := p.pull(q, into); err != nil {
		return fmt.Errorf("find %T: %w", into, err)
	}
	return nil
}

func (p *Checks) OneDeeper() {
	var n Memo
	if err := p.further(&n, "a", 3, "id"); err != nil {
		return
	}
	if n.ID == 0 {
		p.db.Exec("UPDATE none SET n = 1")
		return
	}
	p.db.Model(&n).Update("text", "found")
}

func (p *Checks) PreloadUpdateOne(id uint) error {
	var o Vendor
	if err := p.db.Preload("Goods").First(&o, id).Error; err != nil {
		return err
	}
	return p.db.Model(&o).Update("level", 3).Error
}

func (p *Checks) CreateSaveModel() error {
	o := &Vendor{Name: "a"}
	if err := p.db.Create(o).Error; err != nil {
		return err
	}
	o.Name = "b"
	return p.db.Save(o).Error
}

func (p *Checks) CreateDeleteModel() {
	o := Vendor{Name: "a"}
	p.db.Create(&o)
	p.db.Delete(&o)
	p.db.Unscoped().Delete(&o)
}

func (p *Checks) FirstOrCreateThen(name string) error {
	var o Vendor
	if err := p.db.Where("name = ?", name).FirstOrCreate(&o).Error; err != nil {
		return err
	}
	return p.db.Model(&o).Update("level", 3).Error
}

func (p *Checks) CreateIfZero() {
	o := Vendor{Name: "a"}
	p.db.Create(&o)
	if o.ID != 0 {
		p.db.Exec("UPDATE made SET n = 1")
	}
	if o.ID == 0 {
		p.db.Exec("UPDATE notmade SET n = 1")
	}
}

func (p *Checks) make(o *Vendor) error { return p.db.Create(o).Error }

func (p *Checks) CreateByHelper() error {
	o := Vendor{Name: "a"}
	if err := p.make(&o); err != nil {
		return err
	}
	return p.db.Model(&o).Updates(map[string]any{"level": 1}).Error
}

func (p *Checks) CreateAssoc() {
	o := Vendor{Name: "a"}
	p.db.Create(&o)
	p.db.Model(&o).Association("Labels").Append([]Label{{Word: "x"}})
	p.db.Model(&o).Where("level = 1").Update("level", 2)
}

func (p *Checks) CreateTake() {
	o := Vendor{Name: "a"}
	p.db.Create(&o)
	p.db.Preload("Goods").First(&o)
	var again Vendor
	p.db.First(&again, o.ID)
}

func (p *Checks) LoopCreate(names []string) {
	for _, n := range names {
		o := Vendor{Name: n}
		if err := p.db.Create(&o).Error; err != nil {
			continue
		}
		p.db.Model(&o).UpdateColumn("level", 1)
	}
}

func (p *Checks) SaveThen() {
	o := Vendor{Name: "a"}
	p.db.Save(&o)
	p.db.Model(&o).Update("level", 1)
}

func (p *Checks) Promoted(id uint) {
	it := Crate{}
	it.ID = id
	if it.ID == 0 {
		p.db.Create(&it)
	} else {
		p.db.Save(&it)
	}
}

func (p *Checks) PromotedParam(it *Crate) {
	if it.ID == 0 {
		p.db.Create(it)
		return
	}
	p.db.Save(it)
}

func (p *Checks) Loaded(id uint) error {
	var it Crate
	if err := p.db.First(&it, id).Error; err != nil {
		return err
	}
	it.Amount++
	if err := p.db.Save(&it).Error; err != nil {
		return err
	}
	return p.db.Delete(&it).Error
}

type Clerk struct {
	Id   uint `gorm:"primary_key"`
	Name string
}

type Truck struct {
	Own
	Name string
}

type Own struct {
	Id uint `gorm:"primary_key"`
}

func (p *Checks) Double(c *Clerk) error {
	return p.db.Model(&c).Updates(map[string]any{"name": "a"}).Error
}

func (p *Checks) DoubleDelete(c *Clerk) error { return p.db.Delete(&c).Error }

func (p *Checks) Single(c *Clerk) error {
	return p.db.Model(c).Updates(map[string]any{"name": "a"}).Error
}

func (p *Checks) DoubleSave(c *Clerk) { p.db.Save(&c) }

func (p *Checks) DoubleCreate(c *Clerk) { p.db.Create(&c) }

func (p *Checks) DoubleFirst(c *Clerk) { p.db.First(&c) }

func (p *Checks) DoubleTruck(b *Truck) { p.db.Model(&b).Update("name", "a"); p.db.Delete(&b) }

func (p *Checks) Local(id uint) {
	c := &Clerk{}
	if p.db.First(&c, id).Error != nil {
		return
	}
	p.db.Model(&c).Update("name", "x")
	p.db.Delete(&c)
}

func (p *Checks) MapOfRows(want uint) error {
	var list []Vendor
	if err := p.db.Find(&list).Error; err != nil {
		return err
	}
	set := map[uint]*Vendor{}
	for i := range list {
		set[list[i].ID] = &list[i]
	}
	o, ok := set[want]
	if !ok {
		return nil
	}
	return p.db.Model(o).Update("level", 1).Error
}

func (p *Checks) MapOfPlain(want uint) error {
	var list []Memo
	if err := p.db.Find(&list).Error; err != nil {
		return err
	}
	set := make(map[uint]*Memo, len(list))
	for i := range list {
		set[list[i].ID] = &list[i]
	}
	if n, ok := set[want]; ok {
		return p.db.Model(n).Update("text", "a").Error
	}
	return nil
}

func (p *Checks) DeleteFunc() error {
	var list []Good
	if err := p.db.Find(&list).Error; err != nil {
		return err
	}
	gone := slices.DeleteFunc(list, func(x Good) bool { return x.Age > 90 })
	if len(gone) == 0 {
		return nil
	}
	return p.db.Delete(&gone).Error
}

func (p *Checks) Open(o *Vendor, up map[string]any) error {
	return p.db.Model(&o).Updates(up).Error
}

func (p *Checks) OpenPlain(o *Vendor, up map[string]any) error {
	return p.db.Model(o).Updates(up).Error
}

func (p *Checks) Element() error {
	var list []Vendor
	if err := p.db.Preload("Goods").Find(&list).Error; err != nil {
		return err
	}
	for _, o := range list {
		if err := p.db.Model(&o).Update("level", 1).Error; err != nil {
			return err
		}
	}
	return nil
}

// A structure is copied, also what is embedded in it.
func (p *Checks) CopyParam(id uint) {
	one := Crate{Base: Base{ID: id}, Code: "a"}
	clone := one
	clone.ID = 0
	p.db.Create(&clone)
	if one.ID != 0 {
		p.db.Model(&one).Update("code", "b")
	}
}

func (p *Checks) CopyPointer(it *Crate) {
	clone := *it
	clone.ID = 0
	p.db.Create(&clone)
	p.db.Save(it)
}

func rename(memo Memo) { memo.ID = 7 }

func (p *Checks) CopyArgument(text string) {
	memo := Memo{Text: text}
	rename(memo)
	p.db.Save(&memo)
}

func (p *Checks) CopyElements() {
	list := []Good{{Kind: "a"}, {Kind: "b"}}
	for _, one := range list {
		one.ID = 5
	}
	p.db.Create(&list)
}

func (p *Checks) SamePointer(text string) {
	memo := &Memo{Text: text}
	other := memo
	other.ID = 7
	p.db.Model(memo).Update("text", "b")
}

type options struct{ limit int }

type Option func(*options)

func limited(n int) Option { return func(o *options) { o.limit = n } }

func (p *Checks) list(all ...Option) {
	o := options{}
	for _, one := range all {
		one(&o)
	}
	query := p.db.Model(&Good{})
	if o.limit > 0 {
		query = query.Limit(o.limit)
	}
	query.Find(&[]Good{})
}

func (p *Checks) Options() {
	p.list()
	p.list(limited(3))
}

// A round starts with what the round before has left.
func (p *Checks) FullBatch() {
	batch := make([]Good, 0, 2)
	for _, kind := range strings.Fields("a b c") {
		if len(batch) == 2 {
			p.db.Table("full").Create(&batch)
			batch = nil
		}
		batch = append(batch, Good{Kind: kind})
	}
	if len(batch) > 0 {
		p.db.Table("rest").Create(&batch)
	}
}

func (p *Checks) FirstRound() {
	first := true
	for range strings.Fields("a b") {
		if first {
			p.db.Exec("UPDATE first SET n = 1")
			first = false
			continue
		}
		p.db.Exec("UPDATE others SET n = 1")
	}
}

func (p *Checks) Pages() {
	last := uint(0)
	for round := 0; round < 2; round++ {
		var goods []Good
		query := p.db.Order("id")
		if last > 0 {
			query = query.Where("id > ?", last)
		}
		query.Find(&goods)
		if len(goods) == 0 {
			break
		}
		last = goods[len(goods)-1].ID
	}
	p.db.Exec("UPDATE pages SET n = 1")
}

func (p *Checks) BreakInKnown() {
	for _, name := range []string{"a", "b", "c"} {
		if name == "b" {
			break
		}
		p.db.Exec("UPDATE known SET " + name + " = 1")
	}
}

// What a loop puts into a map or a structure is there in the next round.
func (p *Checks) SeenBefore() {
	seen := map[string]bool{}
	for _, word := range strings.Fields("a b a") {
		if seen[word] {
			p.db.Exec("UPDATE again SET n = 1")
			continue
		}
		seen[word] = true
		p.db.Exec("UPDATE once SET n = 1")
	}
}

type progress struct{ started bool }

func (p *Checks) StartedBefore() {
	state := progress{}
	for range strings.Fields("a b") {
		if !state.started {
			p.db.Exec("UPDATE start SET n = 1")
			state.started = true
		} else {
			p.db.Exec("UPDATE next SET n = 1")
		}
	}
}

func (p *Checks) MapInMap(kinds []string) {
	known := make(map[string]map[string]bool)
	add := func(kind string) {
		if known[kind] == nil {
			known[kind] = make(map[string]bool)
		}
		known[kind]["x"] = true
	}
	for _, kind := range kinds {
		add(kind)
	}
	if len(known["a"]) > 0 {
		p.db.Exec("UPDATE known SET n = 1")
	}
}

func (p *Checks) NilMap() {
	var all map[string]int
	if all == nil {
		p.db.Exec("UPDATE nothing SET n = 1")
	}
	all = map[string]int{}
	if all != nil {
		p.db.Exec("UPDATE something SET n = 1")
	}
}

type Shelf struct {
	ID     uint
	Name   string
	RackID uint
	Rack   Rack
}

type Rack struct {
	ID    uint
	Notes map[string]string `gorm:"serializer:json"`
	Marks []string          `gorm:"serializer:json"`
}

// The rack is zero in all its parts, so it is not saved.
func (p *Checks) ZeroInside(name string) error {
	return p.db.Create(&Shelf{Name: name}).Error
}

// Words says itself how it is stored.
type Words map[string]string

func (w Words) Value() (driver.Value, error) { return fmt.Sprint(len(w)), nil }

func (w *Words) Scan(any) error { return nil }

type Sign struct {
	ID    uint
	Words Words
}

func (p *Checks) StoresItself() error {
	return p.db.Create(&Sign{Words: Words{"a": "b"}}).Error
}

type holder struct{ db **gorm.DB }

func (p *Checks) DoublePointer(id uint, text string) error {
	h := holder{db: &p.db}
	var memo Memo
	if err := (*h.db).First(&memo, id).Error; err != nil {
		return err
	}
	return (*h.db).Model(&memo).Update("text", text).Error
}

// A text that is only sometimes there decides what comes next.
func (p *Checks) TextDecides(by string, desc bool) {
	order := ""
	if by == "age" {
		order = "age"
	} else if by == "kind" {
		order = "kind"
	}
	where := ""
	if desc {
		where += "age > 1"
	}
	if where != "" {
		where = " WHERE " + where
	}
	query := p.db.Model(&Good{})
	if order != "" {
		query = query.Order(order + " DESC")
	} else {
		query = query.Order("id")
	}
	query.Find(&[]Good{})
	p.db.Raw("SELECT 1 FROM goods" + where).Scan(new(int))
}

// Both have a key after that, and the market saves nothing of its own again.
func (p *Checks) CreatedTogether(name string) error {
	market := Market{Title: "a"}
	if err := p.db.FirstOrCreate(&market, Market{Title: "a"}).Error; err != nil {
		return err
	}
	vendor := Vendor{Name: name, Market: &market}
	return p.db.Where(Vendor{MarketID: &market.ID}).FirstOrCreate(&vendor).Error
}

// Seconds is still a number.
type Seconds int64

func (s Seconds) Value() (driver.Value, error) { return int64(s), nil }

func (s *Seconds) Scan(any) error { return nil }

type Visit struct {
	ID        uint
	Page      string
	UpdatedAt Seconds
}

func (p *Checks) NumberStoresItself(page string) error {
	return p.db.Model(&Visit{}).Where("id = ?", 1).Update("page", page).Error
}

func (p *Checks) FirstIsNotFound(page string) error {
	v := Visit{}
	err := p.db.Where("page = ?", page).First(&v).Error
	if err == gorm.ErrRecordNotFound {
		v.Page = page
		return p.db.Create(&v).Error
	}
	if gorm.ErrRecordNotFound != err {
		return p.db.Model(&v).Update("page", "").Error
	}
	return nil
}
