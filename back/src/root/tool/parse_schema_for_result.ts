import { InternalServerErrorException } from '@nestjs/common';
import { z } from 'zod';

export const parseSchemaForResult = function (
  zodSchema: z.ZodTypeAny,
  value: unknown,
): any {
  const schemaParseResult = zodSchema.safeParse(value);

  if (!schemaParseResult.success) {
    throw new InternalServerErrorException(
      "Result of the API doen't match the result schema",
    );
  }

  return schemaParseResult.data;
};
