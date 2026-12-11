import { Form } from '@inertiajs/react';
import { Button } from '@/components/ui/button';
import AccountLayout from '@/layouts/account-layout';

type Props = { user: { name: string; email: string } };

export default function Dashboard({ user }: Props) {
    return (
        <AccountLayout title="Mi cuenta">
            <dl className="grid gap-4 border-y py-5 text-sm">
                <div>
                    <dt className="text-muted-foreground">Nombre</dt>
                    <dd className="[overflow-wrap:anywhere]">{user.name}</dd>
                </div>
                <div>
                    <dt className="text-muted-foreground">Correo electrónico</dt>
                    <dd className="[overflow-wrap:anywhere]">{user.email}</dd>
                </div>
            </dl>
            <Form action="/logout" method="post">
                {({ processing }) => (
                    <Button type="submit" variant="outline" disabled={processing}>
                        {processing ? 'Cerrando sesión…' : 'Cerrar sesión'}
                    </Button>
                )}
            </Form>
        </AccountLayout>
    );
}
