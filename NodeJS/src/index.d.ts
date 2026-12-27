export interface WeatherReport {
  location: string;
  windSpeedKph: number;
  weatherCode: number;
  riskScore: number;
}
export interface WeatherSource {
  assess(city: string): Promise<WeatherReport> | WeatherReport;
}
export interface Logger {
  info?(message: string): void;
  warn?(message: string): void;
}
export interface Assessment {
  riskScore: number;
  trigger: string;
}
export interface Recommendation {
  previousRoute: string;
  newRoute: string;
  previousRisk: number;
  newRisk: number;
  trigger: string;
}
export interface CargoRouter {
  buildRoute(originId: string | null, destinationId: string | null): string;
  assess(route: string): Promise<Assessment>;
  recommend(route: string, shipmentId?: string): Promise<Recommendation | null>;
}
export function createCargoRouter(options?: {
  weather?: WeatherSource;
  riskThreshold?: number;
  minImprovement?: number;
  logger?: Logger;
}): CargoRouter;
export function buildInitialRoute(originId: string | null, destinationId: string | null): string;
export function buildAlternatives(currentRoute: string): string[][];
export function resolveCity(locationId: string | null): string;
export function codeToRisk(code: number, windKph: number): number;
export function createWeatherMonitor(apiUrl: string, logger?: Logger): WeatherSource;
