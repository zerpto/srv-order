import type { ExtensionRoutesProps } from "@zerpto/ui/extension";
import { PageContainer } from "@zerpto/ui";
import { HostProvider } from "./host";
import { messages } from "./messages";
import { NotFoundPage } from "./pages/not-found-page";
import { OrderDetailPage } from "./pages/order-detail-page";
import { OrderFormPage } from "./pages/order-form-page";
import { OrdersPage } from "./pages/orders-page";
import type { PageProps } from "./pages/page-props";
import { matchRoute } from "./router";
import "./styles.css";

/**
 * The module the host loads (`./Routes`). It runs inside the host's `UiProvider` and extension
 * scope, so it adds neither.
 */
export default function Routes(props: ExtensionRoutesProps) {
  const route = matchRoute(props.path);
  const t = messages[props.locale];
  const page: PageProps = { ...props, t };
  return (
    <HostProvider value={{ ...props, t }}>
      {route.page === "list" && <OrdersPage key={route.kind} kind={route.kind} />}
      {route.page === "detail" && (
        <OrderDetailPage key={`${route.kind}/${route.id}`} kind={route.kind} id={route.id} />
      )}
      {route.page === "form" && (
        <OrderFormPage key={`${route.kind}/${route.id ?? "new"}`} kind={route.kind} id={route.id} />
      )}
      {route.page === "not-found" && (
        <PageContainer>
          <NotFoundPage {...page} />
        </PageContainer>
      )}
    </HostProvider>
  );
}
