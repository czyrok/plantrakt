import { createInsertSchema, createSelectSchema } from 'drizzle-zod';
import { deviceSensorData } from 'src/root/database/schema';
import { z } from 'zod';
import { DeviceTokenInput } from '../io/schema';
import { DATA_TYPE_VALUES } from 'src/data_type/type';

export const DeviceSensorData = createSelectSchema(deviceSensorData);

export type DeviceSensorData = z.infer<typeof DeviceSensorData>;

export const NewDeviceSensorData = createInsertSchema(deviceSensorData);

export type NewDeviceSensorData = z.infer<typeof NewDeviceSensorData>;

export const SaveDeviceSensorDataInput = createInsertSchema(deviceSensorData)
  .pick({
    value: true,
  })
  .extend({
    dataType: z.enum(DATA_TYPE_VALUES),
  })
  .merge(DeviceTokenInput);

export type SaveDeviceSensorDataInput = z.infer<
  typeof SaveDeviceSensorDataInput
>;

export const GetDeviceSensorDataResult = DeviceSensorData.pick({
  uuid: true,
  date: true,
  value: true,
});

export type GetDeviceSensorDataResult = z.infer<
  typeof GetDeviceSensorDataResult
>;

export const DeviceSensorDataLimitInput = z
  .string()
  .pipe(
    z.coerce
      .number({
        invalid_type_error: '"device_sensor_data_limit" must be an integer',
      })
      .int()
      .min(1, '"device_sensor_data_limit" must be greater than or equal to 1')
      .max(25, '"device_sensor_data_limit" must be less than or equal to 25'),
  )
  .optional()
  .transform((limit) => (!limit ? 25 : limit));

export type DeviceSensorDataLimitInput = z.infer<
  typeof DeviceSensorDataLimitInput
>;
