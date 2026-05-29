import { beforeEach, describe, expect, it } from 'vitest';
import { fireEvent, render, screen, within } from '@testing-library/react';
import { DataTable } from './DataTable';
import type { Column } from './DataTable';

interface TestRow {
  id: string;
  name: string;
  status: string;
  score: number;
}

const COLUMNS: Column<TestRow>[] = [
  { key: 'id', label: 'ID', sortable: true },
  { key: 'name', label: 'Name', sortable: true },
  { key: 'status', label: 'Status' },
  { key: 'score', label: 'Score', sortable: true },
];

const DATA: TestRow[] = [
  { id: 'S-001', name: 'Alpha', status: 'active', score: 92 },
  { id: 'S-002', name: 'Bravo', status: 'pending', score: 78 },
  { id: 'S-003', name: 'Charlie', status: 'active', score: 85 },
  { id: 'S-004', name: 'Delta', status: 'closed', score: 60 },
  { id: 'S-005', name: 'Echo', status: 'active', score: 95 },
];

describe('DataTable', () => {
  beforeEach(() => {
    localStorage.clear();
  });

  it('renders column headers', () => {
    render(<DataTable columns={COLUMNS} data={DATA} />);
    expect(screen.getByText('ID')).toBeInTheDocument();
    expect(screen.getByText('Name')).toBeInTheDocument();
    expect(screen.getByText('Status')).toBeInTheDocument();
    expect(within(screen.getByRole('table')).getByText('Score')).toBeInTheDocument();
  });

  it('renders all data rows', () => {
    render(<DataTable columns={COLUMNS} data={DATA} />);
    expect(screen.getByText('Alpha')).toBeInTheDocument();
    expect(screen.getByText('Bravo')).toBeInTheDocument();
    expect(screen.getByText('Charlie')).toBeInTheDocument();
    expect(screen.getByText('Delta')).toBeInTheDocument();
    expect(screen.getByText('Echo')).toBeInTheDocument();
  });

  it('sorts ascending when sortable header clicked once', () => {
    render(<DataTable columns={COLUMNS} data={DATA} />);
    const nameHeader = screen.getByText('Name');
    fireEvent.click(nameHeader);

    const rows = screen.getAllByRole('row').slice(1); // skip header
    const cells = rows.map((r) => within(r).getAllByRole('cell')[1].textContent);
    expect(cells).toEqual(['Alpha', 'Bravo', 'Charlie', 'Delta', 'Echo']);
  });

  it('sorts descending when sortable header clicked twice', () => {
    render(<DataTable columns={COLUMNS} data={DATA} />);
    const scoreHeader = screen.getByText('Score');
    fireEvent.click(scoreHeader);
    fireEvent.click(scoreHeader);

    const rows = screen.getAllByRole('row').slice(1);
    const cells = rows.map((r) => within(r).getAllByRole('cell')[3].textContent);
    expect(cells).toEqual(['95', '92', '85', '78', '60']);
  });

  it('filters rows by search input', () => {
    render(<DataTable columns={COLUMNS} data={DATA} searchable />);
    const searchInput = screen.getByPlaceholderText('Search...');
    fireEvent.change(searchInput, { target: { value: 'Alpha' } });
    expect(screen.getByText('Alpha')).toBeInTheDocument();
    expect(screen.queryByText('Bravo')).not.toBeInTheDocument();
  });

  it('does not show search input when searchable is false', () => {
    render(<DataTable columns={COLUMNS} data={DATA} />);
    expect(screen.queryByPlaceholderText('Search...')).not.toBeInTheDocument();
  });

  it('shows a column settings gear on every table', () => {
    render(<DataTable columns={COLUMNS} data={DATA} />);
    expect(screen.getByTestId('column-settings-button')).toBeInTheDocument();
  });

  it('hides and shows selected columns from the settings menu', () => {
    render(<DataTable columns={COLUMNS} data={DATA} />);

    fireEvent.click(screen.getByTestId('column-settings-button'));
    const menu = screen.getByTestId('column-visibility-menu');
    fireEvent.click(within(menu).getByRole('checkbox', { name: 'Status' }));

    expect(within(screen.getByRole('table')).queryByText('Status')).not.toBeInTheDocument();
    expect(screen.queryByText('active')).not.toBeInTheDocument();
    expect(within(screen.getByRole('table')).getByText('Score')).toBeInTheDocument();

    fireEvent.click(within(menu).getByRole('checkbox', { name: 'Status' }));
    expect(within(screen.getByRole('table')).getByText('Status')).toBeInTheDocument();
    expect(screen.getAllByText('active')).toHaveLength(3);
  });

  it('persists hidden columns for the same table storage key', () => {
    const { unmount } = render(
      <DataTable columns={COLUMNS} data={DATA} columnVisibilityStorageKey="specs" />,
    );

    fireEvent.click(screen.getByTestId('column-settings-button'));
    fireEvent.click(screen.getByRole('checkbox', { name: 'Status' }));
    expect(within(screen.getByRole('table')).queryByText('Status')).not.toBeInTheDocument();

    unmount();
    render(<DataTable columns={COLUMNS} data={DATA} columnVisibilityStorageKey="specs" />);

    expect(within(screen.getByRole('table')).queryByText('Status')).not.toBeInTheDocument();
    fireEvent.click(screen.getByTestId('column-settings-button'));
    expect(screen.getByRole('checkbox', { name: 'Status' })).not.toBeChecked();
  });

  it('keeps column visibility separate by table storage key', () => {
    const { unmount } = render(
      <DataTable columns={COLUMNS} data={DATA} columnVisibilityStorageKey="specs" />,
    );

    fireEvent.click(screen.getByTestId('column-settings-button'));
    fireEvent.click(screen.getByRole('checkbox', { name: 'Status' }));
    unmount();

    render(<DataTable columns={COLUMNS} data={DATA} columnVisibilityStorageKey="projects" />);

    expect(within(screen.getByRole('table')).getByText('Status')).toBeInTheDocument();
    fireEvent.click(screen.getByTestId('column-settings-button'));
    expect(screen.getByRole('checkbox', { name: 'Status' })).toBeChecked();
  });

  it('keeps at least one column visible', () => {
    render(<DataTable columns={[COLUMNS[0]]} data={DATA} />);

    fireEvent.click(screen.getByTestId('column-settings-button'));
    expect(screen.getByRole('checkbox', { name: 'ID' })).toBeDisabled();
    expect(within(screen.getByRole('table')).getByText('ID')).toBeInTheDocument();
  });

  it('paginates with custom pageSize', () => {
    render(<DataTable columns={COLUMNS} data={DATA} pageSize={2} />);
    const rows = screen.getAllByRole('row').slice(1);
    expect(rows).toHaveLength(2);
    expect(screen.getByText('1')).toBeInTheDocument(); // page 1
  });

  it('shows empty message when data is empty', () => {
    render(<DataTable columns={COLUMNS} data={[]} emptyMessage="No data found" />);
    expect(screen.getByText('No data found')).toBeInTheDocument();
  });

  it('calls onRowClick when a row is clicked', () => {
    const handleClick = vi.fn();
    render(<DataTable columns={COLUMNS} data={DATA} onRowClick={handleClick} />);
    fireEvent.click(screen.getByText('Alpha'));
    expect(handleClick).toHaveBeenCalledWith(DATA[0]);
  });

  it('renders custom cell via render function', () => {
    const customColumns: Column<TestRow>[] = [
      ...COLUMNS.slice(0, 2),
      {
        key: 'status',
        label: 'Status',
        render: (value) => <span data-testid="custom-status">{String(value).toUpperCase()}</span>,
      },
    ];
    render(<DataTable columns={customColumns} data={DATA} />);
    expect(screen.getAllByTestId('custom-status')[0]).toHaveTextContent('ACTIVE');
  });
});
