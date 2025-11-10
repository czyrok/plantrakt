import { relations, sql } from 'drizzle-orm';
import {
  boolean,
  datetime,
  float,
  foreignKey,
  mysqlEnum,
  mysqlTable,
  primaryKey,
  varchar,
} from 'drizzle-orm/mysql-core';
import { DATA_TYPE_VALUES } from 'src/data_type/type';
import { DATA_VALUE_TYPE_VALUES } from 'src/data_type/value_type';
import { v4 as generateV4Uuid } from 'uuid';

export const users = mysqlTable('users', {
  uuid: varchar('uuid', { length: 36 })
    .primaryKey()
    .$defaultFn(() => generateV4Uuid()),
  username: varchar('username', { length: 100 }).unique().notNull(),
  password: varchar('password', { length: 255 }).notNull(),
});

export const dataTypes = mysqlTable('data_types', {
  uuid: varchar('uuid', { length: 36 })
    .primaryKey()
    .$defaultFn(() => generateV4Uuid()),
  type: mysqlEnum('type', DATA_TYPE_VALUES).notNull(),
  valueType: mysqlEnum('value_type', DATA_VALUE_TYPE_VALUES).notNull(),
  valueMin: float('value_min').notNull(),
  valueMax: float('value_max').notNull(),
});

export const dataTypesRelations = relations(dataTypes, ({ many }) => ({
  deviceSensorData: many(deviceSensorData, {
    relationName: 'device_sensor_data_data_types',
  }),
}));

export const deviceDrafts = mysqlTable('device_drafts', {
  uuid: varchar('uuid', { length: 36 })
    .primaryKey()
    .$defaultFn(() => generateV4Uuid()),
  code: varchar('code', { length: 6 }).notNull(),
  userUuid: varchar('user_uuid', { length: 36 })
    .references(() => users.uuid)
    .notNull(),
  deviceUuid: varchar('device_uuid', { length: 36 }).references(
    () => devices.uuid,
    { onDelete: 'cascade' },
  ),
});

export const devices = mysqlTable('devices', {
  uuid: varchar('uuid', { length: 36 })
    .primaryKey()
    .$defaultFn(() => generateV4Uuid()),
  name: varchar('name', { length: 100 }).notNull(),
  isActivate: boolean('is_activate').default(true).notNull(),
  lastTriggering: datetime('last_triggering'),
  userUuid: varchar('user_uuid', { length: 36 })
    .references(() => users.uuid)
    .notNull(),
});

export const devicesRelations = relations(devices, ({ many }) => ({
  deviceSensorData: many(deviceSensorData, {
    relationName: 'device_sensor_data_devices',
  }),
}));

export const deviceSensorData = mysqlTable(
  'device_sensor_data',
  {
    uuid: varchar('uuid', { length: 36 })
      .notNull()
      .$defaultFn(() => generateV4Uuid()),
    value: float('value').notNull(),
    date: datetime('date')
      .notNull()
      .default(sql`now()`),
    dataTypeUuid: varchar('data_type_uuid', { length: 36 })
      .references(() => dataTypes.uuid)
      .notNull(),
    deviceUuid: varchar('device_uuid', { length: 36 })
      .references(() => devices.uuid, { onDelete: 'cascade' })
      .notNull(),
  },
  (table) => {
    return {
      primaryKey: primaryKey({ columns: [table.deviceUuid, table.uuid] }),
    };
  },
);

export const deviceSensorDataRelations = relations(
  deviceSensorData,
  ({ one }) => ({
    device: one(devices, {
      fields: [deviceSensorData.deviceUuid],
      references: [devices.uuid],
      relationName: 'device_sensor_data_devices',
    }),
    dataType: one(dataTypes, {
      fields: [deviceSensorData.dataTypeUuid],
      references: [dataTypes.uuid],
      relationName: 'device_sensor_data_data_types',
    }),
  }),
);

export const activationSchema = mysqlTable(
  'activation_schema',
  {
    uuid: varchar('uuid', { length: 36 })
      .notNull()
      .$defaultFn(() => generateV4Uuid()),
    name: varchar('name', { length: 100 }).notNull(),
    isActivate: boolean('is_activate').default(true).notNull(),
    lastTriggering: datetime('last_triggering'),
    deviceUuid: varchar('device_uuid', { length: 36 })
      .references(() => devices.uuid)
      .notNull(),
  },
  (table) => {
    return {
      primaryKey: primaryKey({ columns: [table.deviceUuid, table.uuid] }),
    };
  },
);

export const activationSchemaThresholds = mysqlTable(
  'activation_schema_thresholds',
  {
    uuid: varchar('uuid', { length: 36 })
      .notNull()
      .$defaultFn(() => generateV4Uuid()),
    min: float('min').notNull(),
    max: float('max').notNull(),
    dataTypeUuid: varchar('data_type_uuid', { length: 36 })
      .references(() => dataTypes.uuid)
      .notNull(),
    deviceUuid: varchar('device_uuid', { length: 36 }).notNull(),
    activationSchemaUuid: varchar('activation_schema_uuid', {
      length: 36,
    }).notNull(),
  },
  (table) => {
    return {
      primaryKey: primaryKey({
        name: 'activation_schema_thresholds_pk',
        columns: [table.deviceUuid, table.activationSchemaUuid, table.uuid],
      }),
      foreignKey1: foreignKey({
        name: 'activation_schema_thresholds_activation_schema_fk1',
        columns: [table.deviceUuid, table.activationSchemaUuid],
        foreignColumns: [activationSchema.deviceUuid, activationSchema.uuid],
      }),
    };
  },
);
