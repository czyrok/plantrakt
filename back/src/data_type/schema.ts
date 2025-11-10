import { createInsertSchema, createSelectSchema } from 'drizzle-zod';
import { DeviceSensorData } from 'src/device/sensor_data/schema';
import { dataTypes } from 'src/root/database/schema';
import { z } from 'zod';

export const DataType = createSelectSchema(dataTypes);

export type DataType = z.infer<typeof DataType>;

export const DataTypeWithDeviceSensorData = DataType.extend({
  deviceSensorData: z.array(DeviceSensorData),
});

export type DataTypeWithDeviceSensorData = z.infer<
  typeof DataTypeWithDeviceSensorData
>;

export const NewDataType = createInsertSchema(dataTypes).required();

export type NewDataType = z.infer<typeof NewDataType>;

export const GetDataTypeResult = DataType.pick({
  uuid: true,
  type: true,
  valueType: true,
  valueMin: true,
  valueMax: true,
});

export type GetDataTypeResult = z.infer<typeof GetDataTypeResult>;
