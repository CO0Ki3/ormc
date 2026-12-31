alter table customers rename column mail to email;
alter table customers add column active boolean not null default true;
alter table orders drop column note, add column placed_at timestamp(6);
