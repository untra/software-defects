import { z } from "zod";

export const Delay = z.number().int().nonnegative();
