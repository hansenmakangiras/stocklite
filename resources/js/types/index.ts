export interface AuthUser {
    id: number;
    name: string;
    email: string;
}

export interface ToastMessage {
    type: 'success' | 'error' | 'info';
    message: string;
}

export interface PaginationLink {
    url: string | null;
    label: string;
    page?: number | null;
    active: boolean;
}

export interface Paginated<T> {
    data: T[];
    current_page: number;
    last_page: number;
    per_page: number;
    total: number;
    from: number | null;
    to: number | null;
    links: PaginationLink[];
    prev_page_url: string | null;
    next_page_url: string | null;
}

export interface CategoryOption {
    id: number;
    name: string;
}

export interface CategoryRow {
    id: number;
    name: string;
    description: string | null;
    products_count: number;
    created_at: string;
}

export type ProductStatus = 'active' | 'inactive';

export interface ProductRow {
    id: number;
    category_id: number;
    category_name: string;
    sku: string;
    name: string;
    unit: string;
    current_stock: number;
    minimum_stock: number;
    description: string | null;
    status: ProductStatus;
    is_low_stock: boolean;
    has_movements: boolean;
    created_at: string;
}

export interface ProductRecord {
    id: number;
    category_id: number;
    sku: string;
    name: string;
    unit: string;
    current_stock: number;
    minimum_stock: number;
    description: string | null;
    status: ProductStatus;
    created_at: string;
    updated_at: string;
}

export interface StockProductOption {
    id: number;
    sku: string;
    name: string;
    unit: string;
    current_stock: number;
    minimum_stock: number;
}

export interface StockMovementRow {
    id: number;
    product_id: number;
    product_sku: string;
    product_name: string;
    product_unit: string;
    quantity: number;
    stock_before: number;
    stock_after: number;
    reference_number: string | null;
    notes: string | null;
    created_by_name: string;
    created_at: string;
}

export type StockMovementType = 'in' | 'out';

export interface DashboardStats {
    total_products: number;
    active_products: number;
    total_categories: number;
    total_stock_units: number;
    low_stock_count: number;
}

export interface RecentMovementItem {
    id: number;
    product_sku: string;
    product_name: string;
    product_unit: string;
    quantity: number;
    stock_before: number;
    stock_after: number;
    reference_number: string | null;
    created_by_name: string;
    created_at: string;
}

export interface LowStockProductItem {
    id: number;
    sku: string;
    name: string;
    category_name: string;
    unit: string;
    current_stock: number;
    minimum_stock: number;
}

export interface HistoryProductOption {
    id: number;
    sku: string;
    name: string;
}

export interface StockHistoryRow {
    id: number;
    product_id: number;
    product_sku: string;
    product_name: string;
    product_unit: string;
    kind: StockMovementType;
    quantity: number;
    stock_before: number;
    stock_after: number;
    reference_number: string | null;
    notes: string | null;
    created_by_name: string;
    created_at: string;
}

export type ReportKind = 'summary' | 'low_stock' | 'stock_in' | 'stock_out';

export interface ProductReportRow {
    id: number;
    sku: string;
    name: string;
    category_name: string;
    unit: string;
    current_stock: number;
    minimum_stock: number;
    deficit: number;
    status: ProductStatus;
    is_low_stock: boolean;
}

export interface MovementReportRow {
    id: number;
    product_sku: string;
    product_name: string;
    category_name: string;
    product_unit: string;
    kind: StockMovementType;
    quantity: number;
    stock_before: number;
    stock_after: number;
    reference_number: string | null;
    notes: string | null;
    created_by_name: string;
    created_at: string;
}

export interface ReportSummaryTotals {
    total_skus: number;
    total_units: number;
    low_stock_skus: number;
    movement_units: number;
    movement_count: number;
}

export interface AppPageProps {
    name: string;
    status?: string | null;
    auth: {
        user: AuthUser | null;
    };
    [key: string]: unknown;
}
